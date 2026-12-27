//! A circuit as parts and nodes, and what flows in it. One solver for everything: at rest, at a frequency, and in letters.
//!
//! The unknowns are the voltages of the nodes against ground and the currents through all parts whose law speaks of their
//! current (the modified nodal analysis of Ho, Ruehli and Brennan, 1975).
use quod_area::{say, unit, Cx, No, R};
use quod_expr::Expr;
use quod_num::Rat;

/// A size in volt, ampere, ohm, farad or henry: a number, or so many times a letter.
#[derive(Clone, Debug, PartialEq)]
pub struct Size {
    pub times: Rat,
    pub letter: Option<String>,
}
#[derive(Clone, Debug)]
pub struct Part {
    pub name: String,
    /// The letter that a name begins with in SPICE; Z is a Zener diode here, U an ideal amplifier and S a switch
    pub kind: char,
    pub at: Vec<usize>,
    pub size: Size,
    /// F and H: the part whose current they follow
    pub by: Option<usize>,
    /// A transistor that takes its current out of the base
    pub pnp: bool,
}
pub struct Net {
    /// The first is ground
    pub nodes: Vec<String>,
    pub parts: Vec<Part>,
    /// No node was called ground, so this one was taken
    pub taken: Option<String>,
}
pub const KINDS: &[(char, usize, &str)] = &[('R', 2, "ohm"), ('C', 2, "F"), ('L', 2, "H"), ('V', 2, "V"), ('I', 2, "A"), ('D', 2, "V"), ('Z', 2, "V"), ('Q', 3, ""), ('U', 3, ""), ('E', 4, ""), ('G', 4, "S"), ('F', 2, ""), ('H', 2, "ohm"), ('S', 2, "")];
pub fn kind(name: &str) -> Option<&'static (char, usize, &'static str)> {
    let c = name.chars().next()?.to_ascii_uppercase();
    KINDS.iter().find(|k| k.0 == c)
}
pub fn is_ground(n: &str) -> bool {
    matches!(n.to_lowercase().as_str(), "0" | "gnd" | "ground")
}
fn plain(e: &Expr) -> Option<Rat> {
    e.as_rat().or_else(|| e.as_real().and_then(Rat::from_f64))
}
/// `R`, `2 R`, `R/3`
fn letter(e: &Expr) -> Option<(Rat, String)> {
    if let Some(s) = e.as_sym() {
        return Some((Rat::one(), s.to_string())).filter(|_| !quod_expr::is_constant_sym(s) && s.to_string() != "s");
    }
    let [k, x] = e.args_of("Times")? else { return None };
    Some((plain(k).filter(|k| *k > Rat::zero())?, x.as_sym().map(|s| s.to_string())?))
}
pub fn size(e: &Expr, of: &str) -> Option<Size> {
    if let Some((times, l)) = letter(e) {
        return Some(Size { times, letter: Some(l) });
    }
    let times = match e.args_of("Quantity") {
        Some(a) => {
            let (u, t) = (unit::of(e)?, unit::unit(of)?);
            if of.is_empty() || u.dim != t.dim { return None }
            &(&plain(&a[0])? * &u.factor) * &t.factor.recip()
        }
        None => plain(e).filter(|x| of.is_empty() || x.is_zero())?,
    };
    Some(Size { times, letter: None })
}
/// `{"R1", {"in", "0"}, 10 kohm}`
fn part(e: &Expr) -> Option<(&str, &[Expr], &Expr)> {
    let [n, at, v] = e.args_of("List")? else { return None };
    let (name, at) = (n.as_str()?, at.args_of("List")?);
    let k = kind(name)?;
    let fits = match k.0 {
        'F' | 'H' => v.args_of("List").is_some_and(|v| v.len() == 2 && v[0].as_str().is_some() && size(&v[1], k.2).is_some_and(|s| s.letter.is_none())),
        'Q' => v.args_of("List").is_some_and(|v| v.len() == 2 && matches!(v[0].as_str(), Some("npn" | "pnp")) && plain(&v[1]).is_some_and(|b| b > Rat::zero())),
        'U' => v.is_sym("None"),
        'S' => matches!(v.as_str(), Some("open" | "closed")),
        'E' => size(v, "").is_some(),
        c => size(v, k.2).is_some_and(|s| matches!(c, 'V' | 'I' | 'G') || !s.times.is_neg() && (c == 'R' || c == 'D' || !s.times.is_zero())),
    };
    (fits && at.len() == k.1 && at.iter().all(|a| a.as_str().is_some_and(|a| !a.is_empty()))).then_some((name, at, v))
}
pub fn formed(e: &Expr) -> bool {
    let Some([l]) = e.args_of("Circuit") else { return false };
    let mut names: Vec<String> = l.args().iter().filter_map(|p| part(p).map(|p| p.0.to_lowercase())).collect();
    let n = names.len();
    names.sort();
    names.dedup();
    l.is_list() && (1..=100).contains(&n) && n == l.len() && names.len() == n
}
/// Also a text that was surely meant as a circuit: it is read when it is evaluated, and then its fault is said.
pub fn formed_or_text(e: &Expr) -> bool {
    formed(e) || matches!(e.args_of("Circuit"), Some([t]) if t.as_str().is_some())
}
pub fn open(cx: &Cx, e: &Expr) -> R<Net> {
    if let Some([t]) = e.args_of("Circuit") { if let Some(t) = t.as_str() { return cx.refuse(No::Input, crate::read::fault(t)) } }
    if !formed(e) {
        return cx.refuse(No::Input, "This is no circuit. A circuit is written as parts between nodes, such as V1 in 0 12V; R1 in out 10k; R2 out 0 4.7k, and every part has a name of its own");
    }
    let raw: Vec<_> = e.args()[0].args().iter().filter_map(part).collect();
    let mut nodes = vec![String::new()];
    let mut taken = None;
    let every = || raw.iter().flat_map(|p| p.1.iter().filter_map(|a| a.as_str()));
    let ground = every().find(|n| is_ground(n)).map(String::from).or_else(|| {
        let minus = |k: char| raw.iter().find(|p| kind(p.0).is_some_and(|x| x.0 == k)).and_then(|p| p.1[1].as_str());
        taken = minus('V').or_else(|| minus('E')).or_else(|| minus('I')).or_else(|| every().last()).map(String::from);
        taken.clone()
    });
    nodes[0] = ground.unwrap_or_default();
    let mut place = |n: &str| {
        if is_ground(n) && taken.is_none() { return 0 }
        nodes.iter().position(|m| m.eq_ignore_ascii_case(n)).unwrap_or_else(|| { nodes.push(n.into()); nodes.len() - 1 })
    };
    let mut parts: Vec<Part> = vec![];
    for (name, at, v) in &raw {
        let k = kind(name).unwrap_or(&KINDS[0]);
        let none = Size { times: Rat::zero(), letter: None };
        let (size, by) = match k.0 {
            'F' | 'H' => (size(&v.args()[1], k.2).unwrap_or(none), Some(v.args()[0].as_str().unwrap_or(""))),
            'Q' => (size(&v.args()[1], "").unwrap_or(none), None),
            'U' | 'S' => (Size { times: Rat::from(i64::from(v.as_str() == Some("open"))), letter: None }, None),
            _ => (size(v, k.2).unwrap_or(none), None),
        };
        let by = match by {
            None => None,
            Some(n) => match raw.iter().position(|p| p.0.eq_ignore_ascii_case(n) && matches!(kind(p.0), Some((c, ..)) if *c == 'V')) {
                Some(k) => Some(k),
                None => return cx.refuse(No::Input, say!("{name} follows the current through {n}, and there is no voltage source of that name. A source of 0 V measures a current", name, n)),
            },
        };
        parts.push(Part { name: name.to_string(), kind: k.0, at: at.iter().map(|a| place(a.as_str().unwrap_or(""))).collect(), size, by, pnp: k.0 == 'Q' && v.args()[0].as_str() == Some("pnp") });
    }
    Ok(Net { nodes, parts, taken })
}
impl Net {
    pub fn letters(&self) -> bool {
        self.parts.iter().any(|p| p.size.letter.is_some())
    }
    pub fn bent(&self) -> bool {
        self.parts.iter().any(|p| matches!(p.kind, 'D' | 'Z' | 'Q'))
    }
    /// What is still to be said when no node was called ground.
    pub fn note(&self, cx: &mut Cx) {
        if let Some(n) = &self.taken {
            cx.note(say!("Voltages of nodes are against {n}, because no node is called 0 or ground", n));
        }
        if self.parts.iter().any(|p| p.kind == 'V' && p.size.letter.is_none() && p.size.times.abs() > Rat::from(50)) {
            cx.note("Voltages above 50 V are dangerous. This is a calculation for learning and no plan for building");
        }
    }
    pub fn node(&self, cx: &Cx, n: &str) -> R<usize> {
        let k = if is_ground(n) && self.taken.is_none() { Some(0) } else { self.nodes.iter().position(|m| m.eq_ignore_ascii_case(n)) };
        match k {
            Some(k) => Ok(k),
            None => cx.refuse(No::Input, say!("There is no node {n} in this circuit. It has {all}", n, all = self.nodes.join(", "))),
        }
    }
    /// A part by its name, by its kind if there is one of it, `C`, or by its value.
    pub fn part(&self, cx: &Cx, e: &Expr) -> R<usize> {
        let found: Vec<usize> = if let Some(n) = e.as_str() {
            let all = |f: &dyn Fn(&Part) -> bool| self.parts.iter().enumerate().filter(|p| f(p.1)).map(|p| p.0).collect::<Vec<_>>();
            let exact = all(&|p| p.name.eq_ignore_ascii_case(n));
            if exact.is_empty() && n.len() == 1 { all(&|p| p.name.to_ascii_uppercase().starts_with(&n.to_ascii_uppercase())) } else { exact }
        } else {
            self.parts.iter().enumerate().filter(|(_, p)| kind(&p.name).is_some_and(|k| !k.2.is_empty() && size(e, k.2).is_some_and(|s| s == p.size))).map(|p| p.0).collect()
        };
        let all = || self.parts.iter().map(|p| p.name.as_str()).collect::<Vec<_>>().join(", ");
        match found[..] {
            [k] => Ok(k),
            [] => cx.refuse(No::Input, say!("There is no such part in this circuit. It has {all}", all = all())),
            _ => cx.refuse(No::Input, say!("Several parts are meant by this. Say its name: {all}", all = found.iter().map(|k| self.parts[*k].name.as_str()).collect::<Vec<_>>().join(" or "))),
        }
    }
}

// ---------- numbers of three sorts ----------

/// What the equations are made of: fractions, complex machine numbers, or formulas, which cannot be divided on the way.
pub trait Num: Clone {
    fn of(r: &Rat) -> Self;
    fn add(&self, o: &Self) -> Self;
    fn mul(&self, o: &Self) -> Self;
    fn recip(&self) -> Option<Self>;
    /// 0 for nothing; the larger, the better to divide by
    fn weight(&self) -> f64;
    fn neg(&self) -> Self {
        self.mul(&Self::of(&Rat::from(-1)))
    }
    fn sub(&self, o: &Self) -> Self {
        self.add(&o.neg())
    }
}
impl Num for Rat {
    fn of(r: &Rat) -> Rat { r.clone() }
    fn add(&self, o: &Rat) -> Rat { self + o }
    fn mul(&self, o: &Rat) -> Rat { self * o }
    fn recip(&self) -> Option<Rat> { (!self.is_zero()).then(|| Rat::recip(self)) }
    // Short fractions first: every value is exact, so only the length counts
    fn weight(&self) -> f64 { if self.is_zero() { 0.0 } else { 1.0 / (self.num().bits() + self.den().bits()) as f64 } }
}
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct C(pub f64, pub f64);
impl Num for C {
    fn of(r: &Rat) -> C { C(r.to_f64(), 0.0) }
    fn add(&self, o: &C) -> C { C(self.0 + o.0, self.1 + o.1) }
    fn mul(&self, o: &C) -> C { C(self.0 * o.0 - self.1 * o.1, self.0 * o.1 + self.1 * o.0) }
    fn recip(&self) -> Option<C> { let d = self.0 * self.0 + self.1 * self.1; (d > 0.0 && d.is_finite()).then(|| C(self.0 / d, -self.1 / d)) }
    fn weight(&self) -> f64 { self.0.hypot(self.1) }
}

// ---------- the equations ----------

/// What a part does in the state that is looked at. The current counts from the first node through the part to the second.
enum Law<F> {
    Open,
    /// current = y times voltage
    Lets(F),
    /// voltage = z times current + e
    Holds(F, F),
    /// a current whatever the voltage is
    Pushes(F),
}
/// How a diode or a transistor is taken.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum State {
    Off,
    On,
    /// A Zener diode the other way round, a transistor that is fully on
    Full,
}
/// `rows * unknown = right`, with where the current of each part stands among the unknowns; a transistor has two.
pub struct System<F> {
    pub rows: Vec<Vec<F>>,
    pub right: Vec<F>,
    pub flow: Vec<[Option<usize>; 2]>,
}
/// What the parts are worth in this calculation.
pub struct Take<'a, F> {
    pub s: F,
    pub size: &'a dyn Fn(&Size) -> F,
    /// How much of each source works: 0 takes it out
    pub source: &'a dyn Fn(usize) -> F,
    pub states: &'a [State],
}
pub fn drop_of(p: &Part) -> Rat {
    if p.kind == 'D' { p.size.times.clone() } else { Rat::frac(7, 10) }
}
pub fn full() -> Rat {
    Rat::frac(1, 5)
}
fn law<F: Num>(net: &Net, k: usize, t: &Take<F>, ring: bool) -> Law<F> {
    let (p, zero) = (&net.parts[k], F::of(&Rat::zero()));
    let v = (t.size)(&p.size);
    let fixed = |e: F| Law::Holds(zero.clone(), e);
    match p.kind {
        'R' => match v.recip().filter(|_| !ring) { Some(y) => Law::Lets(y), None => Law::Holds(v, zero) },
        'C' => Law::Lets(t.s.mul(&v)),
        'L' => Law::Holds(t.s.mul(&v), zero),
        'V' => fixed(v.mul(&(t.source)(k))),
        'I' => Law::Pushes(v.mul(&(t.source)(k))),
        'S' => if p.size.times.is_zero() { fixed(zero.clone()) } else { Law::Open },
        // The drop of a diode is a source as well, but it belongs to the state and is never taken out
        'D' | 'Z' => match t.states[k] { State::Off => Law::Open, State::On => fixed(F::of(&drop_of(p))), State::Full => fixed(v.neg()) },
        _ => Law::Open,
    }
}
pub fn equations<F: Num>(net: &Net, t: &Take<F>, ring: bool) -> System<F> {
    let (n, zero, one) = (net.nodes.len() - 1, F::of(&Rat::zero()), F::of(&Rat::one()));
    let laws: Vec<Law<F>> = (0..net.parts.len()).map(|k| law(net, k, t, ring)).collect();
    let mut m = n;
    let mut own = |yes: bool| yes.then(|| { m += 1; m - 1 });
    let flow: Vec<[Option<usize>; 2]> = net.parts.iter().zip(&laws).enumerate().map(|(k, (p, l))| match p.kind {
        'Q' => [own(t.states[k] != State::Off), own(t.states[k] == State::Full)],
        'U' | 'E' | 'H' => [own(true), None],
        _ => [own(matches!(l, Law::Holds(..))), None],
    }).collect();
    let mut s = System { rows: vec![vec![zero.clone(); m]; m], right: vec![zero.clone(); m], flow };
    let plus = |s: &mut System<F>, r: Option<usize>, c: Option<usize>, x: &F| if let (Some(r), Some(c)) = (r, c) { s.rows[r][c] = s.rows[r][c].add(x) };
    let less = |s: &mut System<F>, r: Option<usize>, c: Option<usize>, x: &F| plus(s, r, c, &x.neg());
    let at = |k: usize| k.checked_sub(1);
    // The rows of the nodes say what flows out of them: 0. A current through a part leaves its first node and comes to the second
    let through = |s: &mut System<F>, a: usize, b: usize, i: usize| { plus(s, at(a), Some(i), &one); less(s, at(b), Some(i), &one); };
    // The row of a part with a current of its own: v(a) - v(b) ...
    let across = |s: &mut System<F>, r: usize, a: usize, b: usize, x: &F| { plus(s, Some(r), at(a), x); less(s, Some(r), at(b), x); };
    for (k, (p, l)) in net.parts.iter().zip(&laws).enumerate() {
        let v = (t.size)(&p.size);
        let (a, b, i) = (p.at[0], p.at[1], s.flow[k][0]);
        match (p.kind, i) {
            ('Q', None) => {}
            ('Q', Some(i)) => {
                let (c, b, e) = (p.at[0], p.at[1], p.at[2]);
                let way = |r: Rat| F::of(&if p.pnp { -&r } else { r });
                // The current of the base goes in at b and out at e; for pnp it is below 0
                through(&mut s, b, e, i);
                across(&mut s, i, b, e, &one);
                s.right[i] = way(Rat::frac(7, 10));
                match s.flow[k][1] {
                    None => { plus(&mut s, at(c), Some(i), &v); less(&mut s, at(e), Some(i), &v); }
                    Some(j) => { through(&mut s, c, e, j); across(&mut s, j, c, e, &one); s.right[j] = way(full()); }
                }
            }
            // An ideal amplifier: whatever has to come out so that both inputs are equal
            ('U', Some(i)) => { across(&mut s, i, a, b, &one); less(&mut s, at(p.at[2]), Some(i), &one); }
            ('E', Some(i)) => { through(&mut s, a, b, i); across(&mut s, i, a, b, &one); across(&mut s, i, p.at[2], p.at[3], &v.neg()); }
            ('G', _) => for (r, x) in [(a, v.clone()), (b, v.neg())] { plus(&mut s, at(r), at(p.at[2]), &x); less(&mut s, at(r), at(p.at[3]), &x); },
            ('F' | 'H', _) => {
                let j = p.by.and_then(|k| s.flow[k][0]);
                if let Some(i) = i { through(&mut s, a, b, i); across(&mut s, i, a, b, &one); less(&mut s, Some(i), j, &v); } else { plus(&mut s, at(a), j, &v); less(&mut s, at(b), j, &v); }
            }
            _ => match l {
                Law::Open => {}
                Law::Lets(y) => for (r, x) in [(a, y.clone()), (b, y.neg())] { plus(&mut s, at(r), at(a), &x); less(&mut s, at(r), at(b), &x); },
                Law::Holds(z, e) => { let i = i.unwrap_or(0); through(&mut s, a, b, i); across(&mut s, i, a, b, &one); less(&mut s, Some(i), Some(i), z); s.right[i] = e.clone(); }
                Law::Pushes(j) => { if a > 0 { s.right[a - 1] = s.right[a - 1].sub(j); } if b > 0 { s.right[b - 1] = s.right[b - 1].add(j); } }
            },
        }
    }
    s
}
/// Gauss. The determinant comes along; `None` if there is not one answer.
pub fn solve<F: Num>(cx: &Cx, s: &System<F>) -> R<Option<(Vec<F>, F)>> {
    let (mut m, mut b, n) = (s.rows.clone(), s.right.clone(), s.rows.len());
    let mut det = F::of(&Rat::one());
    for k in 0..n {
        cx.spend(8 * ((n - k) * (n - k)) as u64)?;
        // A sum of rounded numbers that cancel is not exactly 0: hold it against what the column began with
        let size = s.rows.iter().map(|r| r[k].weight()).fold(0.0, f64::max);
        let Some(p) = (k..n).max_by(|x, y| m[*x][k].weight().total_cmp(&m[*y][k].weight())).filter(|p| m[*p][k].weight() > 1e-13 * size) else { return Ok(None) };
        if p != k { m.swap(p, k); b.swap(p, k); det = det.neg(); }
        let Some(r) = m[k][k].recip() else { return Ok(None) };
        det = det.mul(&m[k][k]);
        let (top, right) = (m[k].clone(), b[k].clone());
        for i in k + 1..n {
            if m[i][k].weight() == 0.0 { continue }
            let f = m[i][k].mul(&r);
            for j in k + 1..n { if top[j].weight() > 0.0 { m[i][j] = m[i][j].sub(&f.mul(&top[j])); } }
            b[i] = b[i].sub(&f.mul(&right));
        }
    }
    for k in (0..n).rev() {
        let mut x = b[k].clone();
        for j in k + 1..n { x = x.sub(&m[k][j].mul(&b[j])); }
        let Some(r) = m[k][k].recip() else { return Ok(None) };
        b[k] = x.mul(&r);
    }
    Ok(Some((b, det)))
}
/// All voltages and currents. A transistor has the current into its collector and that into its base.
#[derive(Clone, Debug, PartialEq)]
pub struct Flows<F> {
    /// Of the nodes against ground
    pub v: Vec<F>,
    pub i: Vec<F>,
    pub base: Vec<F>,
}
impl<F: Num> Flows<F> {
    pub fn across(&self, p: &Part) -> F {
        match p.kind { 'Q' => self.v[p.at[0]].sub(&self.v[p.at[2]]), 'U' => self.v[p.at[2]].clone(), _ => self.v[p.at[0]].sub(&self.v[p.at[1]]) }
    }
}
pub fn flows<F: Num>(net: &Net, t: &Take<F>, s: &System<F>, x: &[F]) -> Flows<F> {
    let zero = F::of(&Rat::zero());
    let mut v = vec![zero.clone()];
    v.extend(x[..net.nodes.len() - 1].iter().cloned());
    let (mut i, mut base) = (vec![], vec![]);
    for (k, p) in net.parts.iter().enumerate() {
        let own = |j: usize| s.flow[k][j].map(|j| x[j].clone());
        base.push(if p.kind == 'Q' { own(0).unwrap_or(zero.clone()) } else { zero.clone() });
        let size = (t.size)(&p.size);
        i.push(match p.kind {
            'Q' => own(1).unwrap_or_else(|| size.mul(&base[k])),
            'G' => size.mul(&v[p.at[2]].sub(&v[p.at[3]])),
            'F' => p.by.and_then(|j| s.flow[j][0]).map_or(zero.clone(), |j| size.mul(&x[j])),
            _ => own(0).unwrap_or_else(|| match law(net, k, t, false) { Law::Lets(y) => y.mul(&v[p.at[0]].sub(&v[p.at[1]])), Law::Pushes(j) => j, _ => zero.clone() }),
        });
    }
    Flows { v, i, base }
}

// ---------- amplifiers that run away ----------

/// An ideal amplifier has two equal inputs, whichever of them the output leads back to; a real one stays there only if that is the
/// minus input. With an output of -A times the difference that is lacking, the determinant is a polynomial in 1/A. Its roots are the
/// growth rates, so if its ends differ in sign, one of them is above 0. For one amplifier that says all, for several the least.
pub fn runs_away(cx: &Cx, net: &Net, ideal: &System<Rat>, det: &Rat) -> R<bool> {
    if net.parts.iter().all(|p| p.kind != 'U') { return Ok(false) }
    let mut s = System { rows: ideal.rows.clone(), right: ideal.right.clone(), flow: ideal.flow.clone() };
    for (k, p) in net.parts.iter().enumerate().filter(|p| p.1.kind == 'U') {
        let Some(i) = s.flow[k][0] else { continue };
        s.rows[i].iter_mut().for_each(|x| *x = Rat::zero());
        if p.at[2] > 0 { s.rows[i][p.at[2] - 1] = Rat::from(-1) }
    }
    Ok(solve(cx, &s)?.is_some_and(|(_, far)| far.is_neg() != det.is_neg()))
}
/// The same for a circuit with letters or at a frequency; every letter counts as 1.
pub fn check_amplifiers(cx: &mut Cx, net: &Net) -> R<()> {
    if net.bent() || net.parts.iter().all(|p| p.kind != 'U') { return Ok(()) }
    let states = vec![State::Off; net.parts.len()];
    let one = |_: usize| Rat::one();
    let s = equations(net, &Take { s: Rat::zero(), size: &number, source: &one, states: &states }, false);
    // Without direct current, as in an integrator, this says nothing
    let Some((_, det)) = solve(cx, &s)? else { return Ok(()) };
    if !runs_away(cx, net, &s, &det)? { return Ok(()) }
    if net.letters() { cx.note("With equal values for the letters this amplifier would run to one of its limits: its output leads back to the plus input more than to the minus input"); return Ok(()) }
    away(cx, net)
}
fn away<T>(cx: &Cx, net: &Net) -> R<T> {
    let names: Vec<&str> = net.parts.iter().filter(|p| p.kind == 'U').map(|p| p.name.as_str()).collect();
    cx.refuse(No::Undefined, say!("The output leads back to the plus input more than to the minus input ({names}). Such a circuit does not stay at one voltage: the output runs to one of its limits, as in a Schmitt trigger. For an amplifier swap the two inputs; the order here is plus, minus, output", names = names.join(", ")))
}

// ---------- why there is no answer ----------

/// The first node that nothing holds, or the first ring of parts that all insist on a voltage. `rest` means direct current: a
/// capacitor lets nothing through and a coil is a wire.
pub fn fault<T>(cx: &Cx, net: &Net, states: &[State], rest: bool) -> R<T> {
    let mut to: Vec<usize> = (0..net.nodes.len()).collect();
    fn root(to: &[usize], mut k: usize) -> usize { while to[k] != k { k = to[k] } k }
    let holds = |k: usize, p: &Part| match p.kind {
        'V' | 'E' | 'H' => true,
        'L' => rest,
        'R' | 'S' => p.size.letter.is_none() && p.size.times.is_zero(),
        'D' | 'Z' => states[k] != State::Off,
        _ => false,
    };
    // Rings first: the parts that hold a voltage, one after the other; the one that closes a ring is named with those on its way
    let mut used: Vec<usize> = vec![];
    for (k, p) in net.parts.iter().enumerate().filter(|(k, p)| holds(*k, p)) {
        let (a, b) = (root(&to, p.at[0]), root(&to, p.at[1]));
        if a != b { to[a] = b; used.push(k); continue }
        let ring = way(net, &used, p.at[0], p.at[1]);
        let names: Vec<&str> = ring.iter().chain([&k]).map(|k| net.parts[*k].name.as_str()).collect();
        let sources = ring.iter().chain([&k]).filter(|k| matches!(net.parts[**k].kind, 'V' | 'E' | 'H')).count();
        return if ring.is_empty() {
            cx.refuse(No::Undefined, say!("Both ends of {name} are at the same node. That is a short circuit: an ideal source would give a current without end", name = p.name))
        } else if sources == 0 {
            cx.refuse(No::Undefined, say!("The ring of {names} has no resistance at all, so nothing says how much goes round in it. Put a resistor into it", names = names.join(", ")))
        } else {
            cx.refuse(No::Undefined, say!("{names} form a ring in which every part insists on a voltage of its own and nothing limits the current. That is a short circuit. Put a resistor into it, for example the inner one of the battery", names = names.join(", ")))
        };
    }
    for (k, p) in net.parts.iter().enumerate() {
        let joins: &[usize] = match p.kind {
            'C' if rest => &[],
            'I' | 'G' | 'F' => &[],
            'D' | 'Z' if states[k] == State::Off => &[],
            'S' if !p.size.times.is_zero() => &[],
            'U' => &[2, usize::MAX],
            'Q' if states[k] == State::Off => &[],
            'Q' => &[0, 2, 1],
            _ => &[0, 1],
        };
        for w in joins.windows(2) {
            let (a, b) = (root(&to, p.at[w[0]]), root(&to, p.at.get(w[1]).copied().unwrap_or(0)));
            to[a] = b;
        }
    }
    let loose: Vec<&str> = (1..net.nodes.len()).filter(|k| root(&to, *k) != root(&to, 0)).map(|k| net.nodes[k].as_str()).collect();
    if !loose.is_empty() {
        let only = rest && net.parts.iter().any(|p| p.kind == 'C' && p.at.iter().any(|a| loose.contains(&net.nodes[*a].as_str())));
        return if only {
            cx.refuse(No::Undefined, say!("At rest a capacitor lets nothing through, so nothing holds the voltage of {loose}. Put a resistor from there to ground, or ask for a frequency", loose = loose.join(", ")))
        } else {
            cx.refuse(No::Undefined, say!("Nothing leads from {loose} to {ground}, so the voltage there is floating. Look at the names of the nodes, or join them with a part", loose = loose.join(", "), ground = net.nodes[0]))
        };
    }
    cx.refuse(No::Undefined, "The laws of the parts do not settle all voltages and currents of this circuit. Look at the amplifiers and at the sources that follow others: an amplifier needs a way back from its output to its minus input")
}
/// The parts among `used`, which form no ring, on the way from one node to another.
fn way(net: &Net, used: &[usize], from: usize, to: usize) -> Vec<usize> {
    fn go(net: &Net, used: &[usize], at: usize, to: usize, by: &mut Vec<usize>) -> bool {
        if at == to { return true }
        for k in used {
            let p = &net.parts[*k];
            let next = if p.at[0] == at { p.at[1] } else if p.at[1] == at { p.at[0] } else { continue };
            if by.contains(k) { continue }
            by.push(*k);
            if go(net, used, next, to, by) { return true }
            by.pop();
        }
        false
    }
    let mut by = vec![];
    go(net, used, from, to, &mut by);
    by
}

// ---------- direct current ----------

pub fn number(s: &Size) -> Rat {
    s.times.clone()
}
/// The voltages and currents at rest, for every way in which diodes and transistors can settle. All ways are tried, so none is
/// missing. Of two that differ in nothing one is kept.
pub fn at_rest(cx: &mut Cx, net: &Net) -> R<Vec<(Vec<State>, Flows<Rat>)>> {
    if net.letters() {
        return cx.refuse(No::Input, "This needs a number for every part. With letters ask for a voltage as a formula, or for the transfer function");
    }
    let choices: Vec<&[State]> = net.parts.iter().map(|p| match p.kind { 'D' => &[State::Off, State::On][..], 'Z' | 'Q' => &[State::Off, State::On, State::Full], _ => &[State::Off] }).collect();
    let ways = choices.iter().fold(1usize, |n, c| n.saturating_mul(c.len()));
    if ways > 6561 {
        return cx.refuse(No::Unsupported, "Every combination of states of the diodes and transistors is tried, and here there are too many: at most eight transistors, or twelve diodes");
    }
    let one = |_: usize| Rat::one();
    let (mut found, mut free, mut runs): (Vec<(Vec<State>, Flows<Rat>)>, bool, bool) = (vec![], false, false);
    for way in 0..ways {
        let mut k = way;
        let states: Vec<State> = choices.iter().map(|c| { let s = c[k % c.len()]; k /= c.len(); s }).collect();
        let take = Take { s: Rat::zero(), size: &number, source: &one, states: &states };
        let s = equations(net, &take, false);
        let Some((x, det)) = solve(cx, &s)? else {
            if ways == 1 { return fault(cx, net, &states, true) }
            free = true;
            continue;
        };
        let f = flows(net, &take, &s, &x);
        if fits(net, &states, &f) && runs_away(cx, net, &s, &det)? { runs = true; continue }
        if fits(net, &states, &f) && found.iter().all(|(_, g)| *g != f) { found.push((states, f)); }
    }
    if found.is_empty() {
        if runs { return away(cx, net) }
        if free { return fault(cx, net, &choices.iter().map(|c| c[c.len().min(2) - 1]).collect::<Vec<_>>(), true) }
        return cx.refuse(No::Undefined, "With these simple laws the diodes and transistors of this circuit find no state in which all of them agree");
    }
    Ok(found)
}
/// Does every diode and transistor do what its state supposes?
fn fits(net: &Net, states: &[State], f: &Flows<Rat>) -> bool {
    let zero = Rat::zero();
    net.parts.iter().enumerate().all(|(k, p)| {
        let (u, i) = (f.across(p), &f.i[k]);
        match (p.kind, states[k]) {
            ('D', State::Off) => u <= drop_of(p),
            ('Z', State::Off) => u <= drop_of(p) && u >= -&p.size.times,
            ('D' | 'Z', State::On) => *i >= zero,
            ('Z', State::Full) => *i <= zero,
            ('Q', s) => {
                let way = |x: Rat| if p.pnp { -&x } else { x };
                let (be, bc) = (way(&f.v[p.at[1]] - &f.v[p.at[2]]), way(&f.v[p.at[1]] - &f.v[p.at[0]]));
                let (ce, b, c) = (way(u.clone()), way(f.base[k].clone()), way(i.clone()));
                match s {
                    State::Off => be <= Rat::frac(7, 10) && bc <= Rat::frac(7, 10),
                    State::On => b >= zero && ce >= full(),
                    State::Full => b >= zero && c >= zero && c <= &p.size.times * &b,
                }
            }
            _ => true,
        }
    })
}
