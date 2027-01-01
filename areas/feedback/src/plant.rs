//! What people type for a system: `1/(s^2+s+1)`, `K/(s(s+1)(s+5))`, `tf([1],[1 2 1])`. Numerator and denominator are kept as they
//! are given: a pole and a zero that cancel each other are still in the thing itself, and are named in the answers.
use crate::poly::{self, add, common, divide, int, mul, P};
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;
use quod_num::Rat;

/// Powers of the variable, the lowest first, whose coefficients are polynomials in one letter.
pub type B = Vec<P>;
pub fn whole(n: i64) -> Expr {
    Expr::from(n)
}
#[derive(Clone, Debug, PartialEq)]
pub struct Plant {
    pub num: B,
    pub den: B,
    /// s, or z for a system in steps
    pub var: char,
    pub letter: Option<String>,
    pub rate: Option<Rat>,
}
fn tidy(mut b: B) -> B {
    while b.last().is_some_and(P::is_empty) { b.pop(); }
    b
}
fn plus(a: &B, b: &B) -> B {
    let z = vec![];
    tidy((0..a.len().max(b.len())).map(|k| add(a.get(k).unwrap_or(&z), b.get(k).unwrap_or(&z))).collect())
}
fn times(a: &B, b: &B) -> B {
    if a.is_empty() || b.is_empty() { return vec![] }
    let mut r = vec![vec![]; a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() { for (j, y) in b.iter().enumerate() { r[i + j] = add(&r[i + j], &mul(x, y)) } }
    tidy(r)
}
pub fn lift(p: &P) -> B {
    p.iter().map(|x| if x.is_zero() { vec![] } else { vec![x.clone()] }).collect()
}
pub fn flat(b: &B) -> Option<P> {
    b.iter().map(|c| match &c[..] { [] => Some(Rat::zero()), [x] => Some(x.clone()), _ => None }).collect()
}
type F = (B, B);
fn sum(a: F, b: F) -> F {
    // Over the smallest common denominator, so that no factor comes in that nobody wrote
    let (Some(p), Some(q)) = (flat(&a.1), flat(&b.1)) else { return if a.1 == b.1 { (plus(&a.0, &b.0), a.1) } else { (plus(&times(&a.0, &b.1), &times(&b.0, &a.1)), times(&a.1, &b.1)) } };
    let g = common(&p, &q);
    let (u, v) = (divide(&q, &g).0, divide(&p, &g).0);
    (plus(&times(&a.0, &lift(&u)), &times(&b.0, &lift(&v))), lift(&mul(&p, &u)))
}
struct Reader { c: Vec<char>, k: usize, var: Option<char>, letter: Option<String>, strict: bool, deep: usize }
impl Reader {
    fn space(&mut self) -> bool {
        let from = self.k;
        while self.c.get(self.k).is_some_and(|c| c.is_whitespace()) { self.k += 1 }
        self.k > from
    }
    fn next(&mut self) -> Option<char> {
        self.space();
        self.c.get(self.k).copied()
    }
    fn sum(&mut self) -> Option<F> {
        self.deep += 1;
        if self.deep > 60 { return None }
        let mut s: Option<F> = None;
        loop {
            let c = self.next();
            let minus = match c { Some('+') if s.is_some() => { self.k += 1; false } Some('-' | '\u{2212}') => { self.k += 1; true } _ if s.is_none() => false, _ => break };
            let mut t = self.product()?;
            if minus { t.0 = times(&t.0, &vec![vec![int(-1)]]) }
            s = Some(match s { None => t, Some(s) => sum(s, t) });
            if s.as_ref().is_some_and(|s| s.0.len() > 200 || s.1.len() > 200) { return None }
        }
        self.deep -= 1;
        s
    }
    fn product(&mut self) -> Option<F> {
        let mut p = self.power()?;
        // Set after `a/b` where b is no plain number: is 1/s(s+1) one over all of it? Nobody knows, so it is not read.
        let mut open = false;
        loop {
            let spaced = self.space();
            let c = self.c.get(self.k).copied();
            let over = match c {
                Some('*' | '\u{b7}' | '\u{d7}') => { self.k += 1; self.space(); false }
                Some('/') => { self.k += 1; self.space(); true }
                Some(c) if c == '(' || c.is_alphanumeric() || c == '.' => { if open && (self.strict || !spaced) { return None } false }
                _ => return Some(p),
            };
            let q = self.power()?;
            p = if over { if q.0.is_empty() { return None } open = q.0.len() > 1 || q.0[0].len() > 1 || !spaced; (times(&p.0, &q.1), times(&p.1, &q.0)) } else { open = false; (times(&p.0, &q.0), times(&p.1, &q.1)) };
        }
    }
    fn power(&mut self) -> Option<F> {
        let one: B = vec![vec![Rat::one()]];
        let c = self.next()?;
        let b: F = if c == '(' {
            self.k += 1;
            let s = self.sum()?;
            if self.next()? != ')' { return None }
            self.k += 1;
            s
        } else if c.is_ascii_digit() || c == '.' {
            let from = self.k;
            while self.c.get(self.k).is_some_and(|c| c.is_ascii_digit() || *c == '.') { self.k += 1 }
            let x = Rat::parse(&self.c[from..self.k].iter().collect::<String>())?;
            (tidy(vec![if x.is_zero() { vec![] } else { vec![x] }]), one.clone())
        } else if c.is_ascii_alphabetic() {
            let from = self.k;
            while self.c.get(self.k).is_some_and(|c| c.is_ascii_alphanumeric()) { self.k += 1 }
            let w: String = self.c[from..self.k].iter().collect();
            // 2sK is a product, Kp is a name
            let name = if ["kp", "ki", "kd", "tau", "kc", "ku"].contains(&w.to_lowercase().as_str()) { w } else { self.k = from + 1; c.to_string() };
            let low = name.to_lowercase();
            if low == "s" || low == "z" {
                let v = low.chars().next()?;
                if self.var.is_some_and(|w| w != v) { return None }
                self.var = Some(v);
                (vec![vec![], vec![Rat::one()]], one.clone())
            } else {
                if low == "e" || low == "i" || low == "j" || self.letter.as_ref().is_some_and(|l| *l != name) { return None }
                self.letter = Some(name);
                (vec![vec![Rat::zero(), Rat::one()]], one.clone())
            }
        } else { return None };
        self.space();
        let square = self.c.get(self.k) == Some(&'\u{b2}');
        let cube = self.c.get(self.k) == Some(&'\u{b3}');
        let n = if square || cube { self.k += 1; if square { 2 } else { 3 } } else if self.c.get(self.k) == Some(&'^') {
            self.k += 1;
            let shut = self.next()? == '(';
            if shut { self.k += 1; self.space(); }
            let minus = self.c.get(self.k) == Some(&'-');
            if minus { self.k += 1 }
            let from = self.k;
            while self.c.get(self.k).is_some_and(char::is_ascii_digit) { self.k += 1 }
            let n: i64 = self.c[from..self.k].iter().collect::<String>().parse().ok()?;
            if shut { if self.next()? != ')' { return None } self.k += 1 }
            if minus { -n } else { n }
        } else { return Some(b) };
        if n.abs() > 40 || n < 0 && b.0.is_empty() { return None }
        let (x, y) = if n < 0 { (b.1, b.0) } else { b };
        let mut r = (one.clone(), one);
        for _ in 0..n.abs() { r = (times(&r.0, &x), times(&r.1, &y)); if r.0.len() + r.1.len() > 200 { return None } }
        Some(r)
    }
}
fn parsed(t: &str, strict: bool) -> Option<Plant> {
    let mut r = Reader { c: t.chars().collect(), k: 0, var: None, letter: None, strict, deep: 0 };
    let (num, den) = r.sum()?;
    if r.next().is_some() { return None }
    Some(Plant { num, den, var: r.var.unwrap_or('s'), letter: r.letter, rate: None })
}
/// The numbers of `[1 2 1]` or `[1, 2, 1]`, the highest power first.
fn numbers(t: &str) -> Option<P> {
    let v: Option<P> = t.trim().trim_start_matches(['[', '{']).trim_end_matches([']', '}']).split([',', ' ', ';']).filter(|x| !x.is_empty()).map(Rat::parse).collect();
    v.map(|mut v| { v.reverse(); poly::trim(v) }).filter(|v| !v.is_empty())
}
fn typed(t: &str) -> Option<Plant> {
    let t = t.trim();
    let low = t.to_lowercase();
    if let Some(x) = low.strip_prefix("tf(").and_then(|x| x.strip_suffix(')')) {
        let (a, b) = x.split_once("],")?;
        return Some(Plant { num: lift(&numbers(a)?), den: lift(&numbers(b)?), var: 's', letter: None, rate: None });
    }
    let t = low.find("(s)=").or(low.find("(s) =")).map_or(t, |k| &t[t[k..].find('=').map_or(0, |j| k + j + 1)..]);
    let p = parsed(t, true)?;
    // Without the variable it is a number or a letter and no system
    (p.num.len() > 1 || p.den.len() > 1).then_some(p)
}
/// A number as it was written: 0.1 is one tenth.
pub fn value(e: &Expr) -> Option<Rat> {
    e.as_rat().or_else(|| e.as_real().and_then(|x| Rat::parse(&format!("{x}")).or_else(|| Rat::from_f64(x))))
}
fn row(e: &Expr) -> Option<Vec<Expr>> {
    e.is_list().then(|| e.args().to_vec())
}
pub fn matrix(e: &Expr) -> Option<Vec<Vec<Rat>>> {
    let m: Option<Vec<Vec<Rat>>> = row(e)?.iter().map(|r| row(r)?.iter().map(value).collect()).collect();
    m.filter(|m| !m.is_empty() && m.iter().all(|r| r.len() == m[0].len() && !r.is_empty()))
}
pub type M = Vec<Vec<Rat>>;
/// The four matrices of `LinearSystem[{"states", a, b, c, d}, ...]`, whose sizes fit.
pub fn states(e: &Expr) -> Option<[M; 4]> {
    let v = e.args_of("LinearSystem")?.first()?.args();
    if v.len() != 5 || v[0].as_str() != Some("states") { return None }
    let m = [matrix(&v[1])?, matrix(&v[2])?, matrix(&v[3])?, matrix(&v[4])?];
    let n = m[0].len();
    (n <= 30 && m[0][0].len() == n && m[1].len() == n && m[2][0].len() == n && m[3].len() == m[2].len() && m[3][0].len() == m[1][0].len()).then_some(m)
}
/// c (s 1 - a)^-1 b + d over the characteristic polynomial, by Faddeev and LeVerrier, for one input and one output.
pub fn transfer(m: &[M; 4]) -> (P, P) {
    let [a, b, c, d] = m;
    let n = a.len();
    let (mut den, mut num) = (vec![Rat::one()], vec![]);
    let mut x: M = (0..n).map(|i| (0..n).map(|j| int((i == j) as i64)).collect()).collect();
    for k in 1..=n {
        num.push((0..n).fold(Rat::zero(), |s, i| (0..n).fold(s, |s, j| &s + &(&c[0][i] * &(&x[i][j] * &b[j][0])))));
        x = product(a, &x);
        let q = &(0..n).fold(Rat::zero(), |s, i| &s + &x[i][i]) * &Rat::frac(-1, k as i64);
        for (i, r) in x.iter_mut().enumerate() { r[i] = &r[i] + &q }
        den.push(q);
    }
    num.reverse();
    den.reverse();
    (add(&poly::trim(num), &poly::scale(&den, &d[0][0])), den)
}
pub fn product(a: &M, b: &M) -> M {
    a.iter().map(|r| (0..b[0].len()).map(|j| r.iter().zip(b).fold(Rat::zero(), |s, (x, y)| &s + &(x * &y[j]))).collect()).collect()
}
pub fn open(e: &Expr) -> Option<Plant> {
    if let Some([f, about]) = e.args_of("LinearSystem") {
        let var = quod_area::forms::said(about, "variable").and_then(Expr::as_str).map_or('s', |v| if v == "z" { 'z' } else { 's' });
        let rate = quod_area::forms::said(about, "rate").and_then(value);
        if let Some(m) = states(e) { let (n, d) = if m[1][0].len() == 1 && m[2].len() == 1 { transfer(&m) } else { return None }; return Some(Plant { num: lift(&n), den: lift(&d), var, letter: None, rate }) }
        if f.args()[0].as_str() != Some("transfer") { return None }
        let mut letter = None;
        let mut read = |e: &Expr| -> Option<B> {
            let [r] = &row(e)?[..] else { return None };
            let mut b = vec![];
            for c in row(r)?.iter().rev() {
                b.push(match value(c) { Some(x) => if x.is_zero() { vec![] } else { vec![x] }, None => {
                    let p = parsed(&c.to_string(), false)?;
                    if p.num.len() > 1 || p.den.len() > 1 || p.den[0].len() != 1 || letter.is_some() && p.letter != letter { return None }
                    letter = p.letter;
                    poly::scale(p.num.first()?, &p.den[0][0].recip())
                } });
            }
            Some(tidy(b))
        };
        let (num, den) = (read(&f.args()[1])?, read(&f.args()[2])?);
        return (!den.is_empty()).then_some(Plant { num, den, var, letter, rate });
    }
    if e.as_str().is_some() || e.is_list() || matches!(e.head_name(), Some("Quantity" | "Rule")) { return None }
    if let Some(x) = value(e) { return Some(Plant { num: tidy(vec![if x.is_zero() { vec![] } else { vec![x] }]), den: vec![vec![Rat::one()]], var: 's', letter: None, rate: None }) }
    let size = e.to_string();
    if size.len() > 4000 { return None }
    parsed(&size, false).filter(|p| p.num.len() > 1 || p.den.len() > 1)
}
fn coefficients(b: &B, letter: Option<&str>) -> Expr {
    let l = letter.map(Expr::sym);
    let one = |p: &P| match (&p[..], &l) { ([], _) => whole(0), ([x], _) => Expr::rat(x.clone()), (p, Some(l)) => formula(p, l), _ => whole(0) };
    Expr::list(vec![Expr::list(if b.is_empty() { vec![whole(0)] } else { b.iter().rev().map(one).collect() })])
}
/// The polynomial as a formula in this letter, the highest power first.
pub fn formula(p: &[Rat], x: &Expr) -> Expr {
    let term = |(k, c): (usize, &Rat)| {
        let q = match k { 0 => None, 1 => Some(x.clone()), _ => Some(Expr::call("Power", vec![x.clone(), whole(k as i64)])) };
        match q { None => Expr::rat(c.clone()), Some(q) if c.is_one() => q, Some(q) => Expr::call("Times", vec![Expr::rat(c.clone()), q]) }
    };
    let mut v: Vec<Expr> = p.iter().enumerate().filter(|(_, c)| !c.is_zero()).map(term).collect();
    v.reverse();
    match v.len() { 0 => whole(0), 1 => v.remove(0), _ => Expr::call("Plus", v) }
}
impl Plant {
    pub fn of(num: P, den: P, var: char, rate: Option<Rat>) -> Plant {
        Plant { num: lift(&num), den: lift(&den), var, letter: None, rate }
    }
    pub fn plain(&self) -> Option<(P, P)> {
        Some((flat(&self.num)?, flat(&self.den)?))
    }
    pub fn expr(&self) -> Expr {
        let l = self.letter.as_deref();
        let rule = |k: &str, v: Expr| Expr::call("Rule", vec![Expr::str(k), v]);
        let mut about = vec![rule("variable", Expr::str(self.var.to_string()))];
        if let Some(r) = &self.rate { about.push(rule("rate", Expr::rat(r.clone()))) }
        Expr::call("LinearSystem", vec![Expr::list(vec![Expr::str("transfer"), coefficients(&self.num, l), coefficients(&self.den, l)]), Expr::list(about)])
    }
    /// With the sentence that the page shows in place of its numbers
    pub fn told(&self) -> Expr {
        let e = self.expr();
        let mut about = e.args()[1].args().to_vec();
        about.push(Expr::call("Rule", vec![Expr::str("Says"), Expr::str(self.text())]));
        Expr::call("LinearSystem", vec![e.args()[0].clone(), Expr::list(about)])
    }
    pub fn text(&self) -> String {
        let v = self.var;
        let side = |b: &B| -> (String, bool) {
            let mut t = String::new();
            let mut n = 0;
            for (k, c) in b.iter().enumerate().rev().filter(|c| !c.1.is_empty()) {
                let many = c.iter().filter(|x| !x.is_zero()).count() > 1;
                let neg = !many && c.iter().any(Rat::is_neg);
                let w = decimal_poly(&if neg { poly::scale(c, &int(-1)) } else { c.clone() }, self.letter.as_deref().unwrap_or("K"));
                t += match (n, neg) { (0, true) => "-", (0, false) => "", (_, true) => " - ", _ => " + " };
                let x = match k { 0 => String::new(), 1 => v.to_string(), 2 => format!("{v}\u{b2}"), 3 => format!("{v}\u{b3}"), _ => format!("{v}^{k}") };
                let gap = if w.contains('/') { " " } else { "" };
                t += &if k == 0 { w } else if many { format!("({w}){x}") } else if w == "1" { x } else { format!("{w}{gap}{x}") };
                n += 1;
            }
            (if n == 0 { "0".into() } else { t }, n > 1)
        };
        let ((n, a), (d, b)) = (side(&self.num), side(&self.den));
        if d == "1" { return n }
        let shut = |t: String, many: bool| if many { format!("({t})") } else { t };
        format!("{}/{}", shut(n, a), shut(d.clone(), b || d.contains(v) && d.chars().next() != Some(v) || d.contains('/')))
    }
}
/// A fraction in the way that is shorter to read.
pub fn decimal(x: &Rat) -> String {
    let t = format!("{}", x.to_f64());
    if t.len() < 12 && Rat::parse(&t).is_some_and(|y| y == *x) { t } else { x.to_string() }
}
fn decimal_poly(p: &P, l: &str) -> String {
    let v: Vec<String> = p.iter().enumerate().rev().filter(|c| !c.1.is_zero()).map(|(k, c)| { let x = match k { 0 => String::new(), 1 => l.to_string(), _ => format!("{l}^{k}") }; let n = decimal(c); if k == 0 { n } else if n == "1" { x } else { format!("{n} {x}") } }).collect();
    v.join(" + ").replace("+ -", "- ")
}

pub fn is_plant(e: &Expr) -> bool {
    open(e).is_some_and(|p| p.letter.is_none())
}
pub fn read(t: &str) -> Option<Expr> {
    typed(t).filter(|p| p.letter.is_none() && p.plain().is_some()).map(|p| p.expr())
}
pub fn is_gain(e: &Expr) -> bool {
    open(e).is_some_and(|p| p.letter.is_some())
}
pub fn read_gain(t: &str) -> Option<Expr> {
    typed(t).filter(|p| p.letter.is_some()).map(|p| p.expr())
}
pub fn said(e: &Expr) -> String {
    open(e).map_or_else(|| e.to_string(), |p| p.text())
}
pub struct Given { pub num: P, pub den: P, pub var: char, pub rate: Option<Rat> }
/// A system without letters. Factors that numerator and denominator share stay in it.
pub fn need(cx: &mut Cx, e: &Expr) -> R<Given> {
    let Some(p) = open(e) else { return cx.refuse(No::Input, "Give a transfer function such as 1/(s^2+s+1), with one input and one output") };
    let Some((num, den)) = p.plain() else { return cx.refuse(No::Input, say!("Give a number for {k}, or ask for which {k} the loop is stable", k = p.letter.as_deref().unwrap_or("the letter"))) };
    if num.is_empty() { return cx.refuse(No::Input, "This system gives 0 whatever goes in") }
    cx.spend(400 * (num.len() * den.len()) as u64)?;
    Ok(Given { num, den, var: p.var, rate: p.rate })
}
/// The same for what needs time that runs on evenly.
pub fn in_time(cx: &mut Cx, e: &Expr) -> R<Given> {
    let g = need(cx, e)?;
    if g.var == 'z' { return cx.refuse(No::Unsupported, "This works for systems in s so far, and not for those in z, which run in steps") }
    if g.num.len() > g.den.len() { return cx.refuse(No::Undefined, "The numerator has a higher power of s than the denominator, so a step at the input would give an infinite answer. No real thing does that: something is missing in the denominator") }
    Ok(g)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn systems_are_read_as_they_are_written() {
        let get = |t: &str| typed(t).map(|p| p.text());
        for (t, want) in [("1/(s^2+s+1)", "1/(s\u{b2} + s + 1)"), ("K/(s(s+1)(s+5))", "K/(s\u{b3} + 6s\u{b2} + 5s)"), ("(s+2)/(s²+3s+2)", "(s + 2)/(s\u{b2} + 3s + 2)"), ("tf([1 2],[1 0.5 3])", "(s + 2)/(s\u{b2} + 0.5s + 3)"), ("G(s) = 5/(2s+1)", "5/(2s + 1)"), ("2 + 1/s", "(2s + 1)/s"), ("1/s + 1/(s(s+1))", "(s + 2)/(s\u{b2} + s)"), ("s^3+2s^2+(K+1)s+5", "s\u{b3} + 2s\u{b2} + (K + 1)s + 5")] { assert_eq!(get(t).as_deref(), Some(want), "{t}") }
        for t in ["1/s(s+1)", "1/2s", "5", "1/(s+1", "a b/s", "1/(s-s)", "hello"] { assert!(get(t).is_none(), "{t}: {:?}", get(t)) }
        assert!(open(&read("(s-1)/((s-1)(s+2))").unwrap()).is_some_and(|p| p.num.len() == 2 && p.den.len() == 3));
        assert!(open(&read_gain("K/(s(s+1))").unwrap()).is_some_and(|p| p.letter.as_deref() == Some("K")));
    }
    #[test]
    fn matrices_become_the_same_function() {
        let q = |v: &[&[i64]]| -> M { v.iter().map(|r| r.iter().map(|x| int(*x)).collect()).collect() };
        let (n, d) = transfer(&[q(&[&[0, 1], &[-2, -3]]), q(&[&[0], &[1]]), q(&[&[4, 5]]), q(&[&[0]])]);
        assert_eq!((n, d), (vec![int(4), int(5)], vec![int(2), int(3), int(1)]));
    }
}
