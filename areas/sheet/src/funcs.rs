//! The functions of sheets under their usual names. What each one does stands in `help`, with an example that a test asks.
use crate::engine::{order, Engine, Grid, A};
use crate::help;
use crate::parse::{letters, F};
use crate::value::{seconds, civil, dated, fixed, month, month_days, number, round, serial, thousands, Fault, Look, FIRST, N, V};
use quod_area::say;
use quod_expr::Expr;
use quod_num::{Int, Rat};

/// A value, or the fault that it ends with.
type Q<T = V> = Result<T, V>;

/// `>5`, `<>x`, `a*`, `7`: what SUMIF and its like count.
pub struct Test {
    op: u8,
    to: V,
}
impl Test {
    pub fn of(v: &V) -> Test {
        let V::Text(t) = v else { return Test { op: b'=', to: v.clone() } };
        let (op, rest) = [("<>", b'!'), (">=", b'g'), ("<=", b'l'), ("=", b'='), (">", b'>'), ("<", b'<')].iter().find_map(|(s, o)| Some((*o, t.strip_prefix(s)?))).unwrap_or((b'=', t));
        let to = number(rest.trim()).or_else(|| dated(rest.trim()).map(V::date)).unwrap_or_else(|| V::Text(rest.into()));
        Test { op, to }
    }
    pub fn holds(&self, v: &V) -> bool {
        use std::cmp::Ordering::*;
        let same = || match (&self.to, v) {
            (V::Text(p), V::Text(t)) => wild(p, t),
            (V::Text(p), V::Empty) => p.is_empty(),
            (V::Num(a, _), V::Num(b, _)) => a == b,
            (V::Num(a, _), V::Text(t)) => matches!(number(t.trim()), Some(V::Num(b, _)) if *a == b),
            (V::Bool(a), V::Bool(b)) => a == b,
            (V::Empty, V::Num(n, _)) => n.zero(),
            _ => false,
        };
        // Larger and smaller compare only what is alike
        let o = match (&self.to, v) { (V::Num(..), V::Num(..)) | (V::Text(_), V::Text(_)) => Some(order(v, &self.to)), _ => None };
        match self.op { b'=' => same(), b'!' => !same(), b'>' => o == Some(Greater), b'<' => o == Some(Less), b'g' => matches!(o, Some(Greater | Equal)), _ => matches!(o, Some(Less | Equal)) }
    }
}
/// * stands for any signs, ? for one, and ~ in front takes a sign as it is.
pub fn wild(p: &str, t: &str) -> bool {
    let t: Vec<char> = t.to_lowercase().chars().collect();
    let p: Vec<char> = p.to_lowercase().chars().collect();
    let mut ends = vec![false; t.len() + 1];
    ends[0] = true;
    let mut k = 0;
    while k < p.len() {
        let mut next = vec![false; t.len() + 1];
        let plain = p[k] == '~' && k + 1 < p.len();
        if plain { k += 1 }
        if p[k] == '*' && !plain { let mut on = false; for i in 0..=t.len() { on |= ends[i]; next[i] = on } } else { for i in 0..t.len() { next[i + 1] = ends[i] && (t[i] == p[k] || p[k] == '?' && !plain) } }
        ends = next;
        k += 1;
    }
    ends[t.len()]
}
fn bad<T>(f: Fault) -> Q<T> {
    Err(V::Fault(f))
}
fn yes(b: bool) -> Q {
    Ok(V::Bool(b))
}

impl Engine<'_> {
    pub fn call(&mut self, name: &str, a: &[F]) -> A {
        let Some(h) = help::find(name) else {
            let s = match name {
                "TODAY" | "NOW" | "RAND" | "RANDBETWEEN" | "RANDARRAY" => say!("{n} gives something else every time, so it is not worked out here. Type the value itself", n = name),
                "INDIRECT" | "OFFSET" => say!("{n} chooses its cells while it runs, which cannot be followed here", n = name),
                _ => say!("There is no function {n} here", n = name),
            };
            return A::One(self.fault(Fault::Name, s));
        };
        let (least, most) = h.takes();
        if a.len() < least || a.len() > most {
            let s = say!("{n} is written {n}({args})", n = h.name, args = h.args);
            return A::One(self.fault(Fault::Value, s));
        }
        let r = match h.name {
            "INDEX" => return self.index(a).unwrap_or_else(A::One),
            "IF" | "IFS" | "SWITCH" | "CHOOSE" | "IFERROR" | "IFNA" => return self.choice(h.name, a).unwrap_or_else(A::One),
            "ROW" | "COLUMN" => match a.first() { None => self.here.map_or_else(|| bad(Fault::Value), |p| Ok(V::int(if h.name == "ROW" { p.0 } else { p.1 } as i64 + 1))), Some(F::Cell(c) | F::Range(c, _)) => Ok(V::int(if h.name == "ROW" { c.row } else { c.col } as i64 + 1)), _ => bad(Fault::Value) },
            "SUBTOTAL" => self.subtotal(a),
            _ => {
                let v: Vec<A> = a.iter().map(|f| self.eval(f)).collect();
                // One count for every condition of a range: how different values are counted
                if let ("COUNTIF" | "SUMIF", A::Many(g)) = (h.name, v.get(1).unwrap_or(&A::One(V::Empty))) {
                    if g.len() > 1 {
                        let mut out = g.clone();
                        for x in &mut out.v { let mut one = v.clone(); one[1] = A::One(x.clone()); *x = if self.tired() { V::Fault(Fault::Number) } else { self.run(h.name, a, &one).unwrap_or_else(|f| f) } }
                        return A::Many(out);
                    }
                }
                self.run(h.name, a, &v)
            }
        };
        A::One(r.unwrap_or_else(|f| f))
    }
    fn choice(&mut self, name: &str, a: &[F]) -> Q<A> {
        let given = |f: &F| !matches!(f, F::Nothing);
        Ok(match name {
            "IF" => { let c = self.one(&a[0]); if self.truth(&c)? { self.eval(&a[1]) } else { a.get(2).map_or(A::One(V::Bool(false)), |f| if given(f) { self.eval(f) } else { A::One(V::int(0)) }) } }
            "IFS" => {
                for p in a.chunks(2) {
                    let c = self.one(&p[0]);
                    if self.truth(&c)? { return p.get(1).map_or(bad(Fault::Value), |f| Ok(self.eval(f))) }
                }
                return Err(self.fault(Fault::Missing, say!("None of the conditions of IFS holds")));
            }
            "SWITCH" => {
                let x = self.sound(&a[0])?;
                for p in a[1..].chunks(2) {
                    let [c, v] = p else { return Ok(self.eval(&p[0])) };
                    if order(&self.sound(c)?, &x).is_eq() { return Ok(self.eval(v)) }
                }
                return Err(self.fault(Fault::Missing, say!("None of the values of SWITCH fits")));
            }
            "CHOOSE" => { let k = self.one(&a[0]); let k = self.whole(&k)?; match usize::try_from(k).ok().filter(|k| *k > 0).and_then(|k| a.get(k)) { Some(f) => self.eval(f), None => return Err(self.fault(Fault::Value, say!("CHOOSE has no value number {k}", k))) } }
            _ => {
                let before = self.said.len();
                let v = self.eval(&a[0]);
                match &v {
                    A::One(V::Fault(f)) if name == "IFERROR" || *f == Fault::Missing => { self.said.truncate(before); a.get(1).map_or(A::One(V::Empty), |f| self.eval(f)) }
                    _ => v,
                }
            }
        })
    }
    fn sound(&mut self, f: &F) -> Q {
        match self.one(f) { v @ V::Fault(_) => Err(v), v => Ok(v) }
    }
    fn truth(&mut self, v: &V) -> Q<bool> {
        match v {
            V::Bool(b) => Ok(*b),
            V::Text(t) if t.eq_ignore_ascii_case("true") => Ok(true),
            V::Text(t) if t.eq_ignore_ascii_case("false") => Ok(false),
            V::Text(t) => Err(self.fault(Fault::Value, say!("{t} is a text and neither true nor false", t = Expr::str(format!("\"{t}\""))))),
            v => Ok(!self.num(v)?.0.zero()),
        }
    }
    fn single(&mut self, a: &A) -> Q {
        match a {
            A::One(v @ V::Fault(_)) => Err(v.clone()),
            A::One(v) => Ok(v.clone()),
            A::Many(g) if g.len() == 1 => Ok(g.at(0, 0)),
            A::Many(_) => Err(self.fault(Fault::Value, say!("A single value is needed here, and not a range"))),
        }
    }
    fn n(&mut self, a: &A) -> Q<N> {
        let v = self.single(a)?;
        Ok(self.num(&v)?.0)
    }
    fn f(&mut self, a: &A) -> Q<f64> {
        Ok(self.n(a)?.f())
    }
    fn whole(&mut self, v: &V) -> Q<i64> {
        let r = self.num(v)?.0.rat();
        let n = if r.is_neg() { -(-&r).floor() } else { r.floor() };
        n.to_i64().filter(|n| n.abs() < 1 << 40).map_or_else(|| bad(Fault::Number), Ok)
    }
    fn int(&mut self, a: &A) -> Q<i64> {
        let v = self.single(a)?;
        self.whole(&v)
    }
    fn text(&mut self, a: &A) -> Q<String> {
        Ok(self.single(a)?.text())
    }
    /// The numbers of the arguments: in a range only what is a number counts, a value typed into the formula is made one.
    fn nums(&mut self, a: &[A]) -> Q<Vec<(N, Look)>> {
        let mut out = vec![];
        for x in a {
            match x {
                A::One(V::Empty) => {}
                A::One(v) => out.push(self.num(v)?),
                A::Many(g) => for v in &g.v { match v { V::Num(n, l) => out.push((n.clone(), *l)), V::Fault(f) => return bad(*f), _ => {} } },
            }
        }
        Ok(out)
    }
    fn plain(&mut self, a: &[A]) -> Q<Vec<N>> {
        Ok(self.nums(a)?.into_iter().map(|x| x.0).collect())
    }
    fn none<T>(&mut self, name: &str) -> Q<T> {
        Err(self.fault(Fault::Div, say!("{n} finds no numbers there", n = name)))
    }
    fn run(&mut self, name: &str, src: &[F], a: &[A]) -> Q {
        let arg = |k: usize| a.get(k).filter(|_| !matches!(src[k], F::Nothing));
        // How the numbers that go in are shown is how the sum of them is
        let look = |v: &[(N, Look)]| v.iter().map(|x| x.1).find(|l| *l != Look::Plain).unwrap_or(Look::Plain);
        Ok(match name {
            // ---------- adding and counting ----------
            "SUM" => { let v = self.nums(a)?; let l = look(&v); V::Num(v.iter().fold(N::int(0), |s, x| s.add(&x.0)), l) }
            "PRODUCT" => { let v = self.plain(a)?; V::n(if v.is_empty() { N::int(0) } else { v.iter().fold(N::int(1), |s, x| s.mul(x)) }) }
            "SUMSQ" => V::n(self.plain(a)?.iter().fold(N::int(0), |s, x| s.add(&x.mul(x)))),
            "AVERAGE" => { let v = self.nums(a)?; if v.is_empty() { return self.none(name) } let l = look(&v); let v: Vec<N> = v.into_iter().map(|x| x.0).collect(); V::Num(mean(&v), l) }
            "MIN" | "MAX" => { let v = self.nums(a)?; let m = if name == "MIN" { v.into_iter().min_by(|x, y| x.0.cmp(&y.0)) } else { v.into_iter().max_by(|x, y| x.0.cmp(&y.0)) }; m.map_or(V::int(0), |(n, l)| V::Num(n, l)) }
            "COUNT" => V::int(a.iter().map(|x| match x { A::One(v) => i64::from(matches!(v, V::Num(..) | V::Bool(_)) || matches!(v, V::Text(t) if number(t.trim()).is_some())), A::Many(g) => g.v.iter().filter(|v| matches!(v, V::Num(..))).count() as i64 }).sum()),
            "COUNTA" => V::int(a.iter().map(|x| match x { A::One(v) => i64::from(!matches!(v, V::Empty)), A::Many(g) => g.v.iter().filter(|v| !matches!(v, V::Empty)).count() as i64 }).sum()),
            "COUNTBLANK" => { let g = a[0].clone().grid(); V::int((g.len() - g.v.iter().filter(|v| !matches!(v, V::Empty) && !matches!(v, V::Text(t) if t.is_empty())).count()) as i64) }
            "SUMPRODUCT" => {
                let g: Vec<Grid> = a.iter().map(|x| x.clone().grid()).collect();
                if g.iter().any(|x| (x.rows, x.cols) != (g[0].rows, g[0].cols)) { return Err(self.fault(Fault::Value, say!("The ranges of SUMPRODUCT have to be equally large"))) }
                let mut s = N::int(0);
                for r in 0..g[0].have.0 { for c in 0..g[0].have.1 {
                    let mut p = N::int(1);
                    for x in &g { p = match x.at(r, c) { V::Num(n, _) => p.mul(&n), V::Fault(f) => return bad(f), _ => N::int(0) } }
                    s = s.add(&p);
                } }
                V::n(s)
            }
            // ---------- with a condition ----------
            "SUMIF" | "AVERAGEIF" => { let r = [a[0].clone(), a[1].clone()]; let v = arg(2).unwrap_or(&a[0]).clone(); self.picked(if name == "SUMIF" { "SUMIFS" } else { "AVERAGEIFS" }, Some(&v), &r)? }
            "COUNTIF" | "COUNTIFS" => self.picked("COUNTIFS", None, a)?,
            "SUMIFS" | "AVERAGEIFS" | "MINIFS" | "MAXIFS" => self.picked(name, Some(&a[0]), &a[1..])?,
            // ---------- logic ----------
            "AND" | "OR" | "XOR" => {
                let mut v = vec![];
                for x in a { match x { A::One(x) => v.push(self.truth(x)?), A::Many(g) => for x in &g.v { match x { V::Bool(_) | V::Num(..) => v.push(self.truth(x)?), V::Fault(f) => return bad(*f), _ => {} } } } }
                if v.is_empty() { return bad(Fault::Value) }
                V::Bool(match name { "AND" => v.iter().all(|b| *b), "OR" => v.contains(&true), _ => v.iter().filter(|b| **b).count() % 2 == 1 })
            }
            "NOT" => { let v = self.single(&a[0])?; V::Bool(!self.truth(&v)?) }
            "TRUE" => V::Bool(true),
            "FALSE" => V::Bool(false),
            "NA" => return bad(Fault::Missing),
            "ISBLANK" => return yes(matches!(a[0], A::One(V::Empty))),
            "ISNUMBER" => return yes(matches!(a[0], A::One(V::Num(..)))),
            "ISTEXT" => return yes(matches!(a[0], A::One(V::Text(_)))),
            "ISLOGICAL" => return yes(matches!(a[0], A::One(V::Bool(_)))),
            "ISERROR" => return yes(matches!(a[0], A::One(V::Fault(_)))),
            "ISNA" => return yes(matches!(a[0], A::One(V::Fault(Fault::Missing)))),
            "ISEVEN" | "ISODD" => { let n = self.int(&a[0])?; V::Bool((n % 2 == 0) == (name == "ISEVEN")) }
            "N" => match self.single(&a[0])? { v @ V::Num(..) => v, V::Bool(b) => V::int(i64::from(b)), _ => V::int(0) },
            // ---------- numbers ----------
            "ABS" => { let v = self.single(&a[0])?; let (n, l) = self.num(&v)?; V::Num(if n.below() { n.neg() } else { n }, l) }
            "SIGN" => { let n = self.n(&a[0])?; V::int(if n.zero() { 0 } else if n.below() { -1 } else { 1 }) }
            "SQRT" => { let n = self.n(&a[0])?; match n.root() { Some(r) => V::n(r), None => return Err(self.fault(Fault::Number, say!("There is no square root of {n} among the usual numbers", n = V::n(n).expr()))) } }
            "POWER" => { let (x, y) = (self.n(&a[0])?, self.n(&a[1])?); x.pow(&y).map_or_else(|| bad(Fault::Number), |n| Ok(V::n(n)))? }
            "EXP" | "SIN" | "COS" | "TAN" | "ASIN" | "ACOS" | "ATAN" | "RADIANS" | "DEGREES" | "LN" | "LOG10" => {
                let n = self.n(&a[0])?;
                let x = n.f();
                if n.zero() && matches!(name, "SIN" | "TAN" | "ASIN" | "ATAN" | "RADIANS" | "DEGREES") { return Ok(V::int(0)) }
                let y = match name { "EXP" => x.exp(), "SIN" => x.sin(), "COS" => x.cos(), "TAN" => x.tan(), "ASIN" => x.asin(), "ACOS" => x.acos(), "ATAN" => x.atan(), "RADIANS" => x.to_radians(), "DEGREES" => x.to_degrees(), "LN" => x.ln(), _ => x.log10() };
                if matches!(name, "LN" | "LOG10") && x <= 0.0 { return Err(self.fault(Fault::Number, say!("Only numbers above 0 have a logarithm"))) }
                real(y)?
            }
            "LOG" => { let x = self.f(&a[0])?; let b = match arg(1) { Some(b) => self.f(b)?, None => 10.0 }; if x <= 0.0 || b <= 0.0 || b == 1.0 { return Err(self.fault(Fault::Number, say!("Only numbers above 0 have a logarithm"))) } real(if b == 10.0 { x.log10() } else if b == 2.0 { x.log2() } else { x.ln() / b.ln() })? }
            "ATAN2" => { let (x, y) = (self.f(&a[0])?, self.f(&a[1])?); if x == 0.0 && y == 0.0 { return bad(Fault::Div) } real(y.atan2(x))? }
            "PI" => V::n(N::About(std::f64::consts::PI)),
            "INT" => { let n = self.n(&a[0])?; V::n(N::Exact(Rat::from(n.rat().floor()))) }
            "ROUND" | "ROUNDUP" | "ROUNDDOWN" | "TRUNC" => {
                let v = self.single(&a[0])?;
                let (n, l) = self.num(&v)?;
                let k = match arg(1) { Some(k) => self.int(k)?.clamp(-300, 300), None => 0 };
                let r = n.rat();
                V::Num(N::Exact(if name == "ROUND" { round(&r, k) } else { steps(&r, &Rat::from(10).pow(-k), name == "ROUNDUP") }), l)
            }
            "MROUND" | "CEILING" | "FLOOR" | "CEILING.MATH" | "FLOOR.MATH" => {
                let (x, m) = (self.n(&a[0])?.rat(), match arg(1) { Some(m) => self.n(m)?.rat(), None => Rat::one() });
                let (old, down) = (!name.ends_with(".MATH"), name.starts_with("FLOOR"));
                if old && m.is_neg() && !x.is_neg() && !x.is_zero() { return Err(self.fault(Fault::Number, say!("The number and the multiple need the same sign"))) }
                // Two negative numbers turn the older pair round: up is away from 0 for them
                let down = down != (old && m.is_neg());
                let m = m.abs();
                if m.is_zero() { return Ok(V::int(0)) }
                let q = &x / &m;
                let k = match name { "MROUND" => round(&q, 0), _ if down => Rat::from(q.floor()), _ => -&Rat::from((-&q).floor()) };
                V::n(N::Exact(&k * &m))
            }
            "EVEN" | "ODD" => {
                let x = self.n(&a[0])?.rat();
                let (s, x) = (x.is_neg(), x.abs());
                let up = -(-&x).floor();
                let up = if (up.to_i64().ok_or(V::Fault(Fault::Number))? % 2 == 0) == (name == "EVEN") { up } else { &up + &Int::ONE };
                V::n(N::Exact(Rat::from(if s { -up } else { up })))
            }
            "MOD" | "QUOTIENT" => {
                let v = self.single(&a[0])?;
                let ((x, l), y) = (self.num(&v)?, self.n(&a[1])?.rat());
                let x = x.rat();
                if y.is_zero() { return Err(self.fault(Fault::Div, say!("Something is divided by 0 or by an empty cell"))) }
                let q = &x / &y;
                // MOD(end - start, 1) is how a time over midnight is taken
                V::Num(N::Exact(if name == "MOD" { &x - &(&Rat::from(q.floor()) * &y) } else { steps(&q, &Rat::one(), false) }), if l == Look::Time && name == "MOD" { l } else { Look::Plain })
            }
            "GCD" | "LCM" => {
                let mut r = if name == "GCD" { Int::ZERO } else { Int::ONE };
                for n in self.plain(a)? { let n = n.rat(); if n.is_neg() { return bad(Fault::Number) } r = if name == "GCD" { r.gcd(&n.floor()) } else { r.lcm(&n.floor()) } }
                V::n(N::Exact(Rat::from(r)))
            }
            "FACT" | "COMBIN" | "PERMUT" => {
                let n = self.int(&a[0])?;
                let k = if name == "FACT" { n } else { self.int(&a[1])? };
                if n < 0 || k < 0 || k > n || n > 10_000 { return bad(Fault::Number) }
                let mut r = N::int(1);
                for i in 0..if name == "COMBIN" { k.min(n - k) } else { k } { r = r.mul(&N::int(n - i)); if name == "COMBIN" { r = r.div(&N::int(i + 1)).unwrap_or(r) } }
                if !r.f().is_finite() { return bad(Fault::Number) }
                V::n(r)
            }
            // ---------- statistics ----------
            "MEDIAN" => { let mut v = self.nums(a)?; if v.is_empty() { return self.none(name) } let l = look(&v); v.sort_by(|x, y| x.0.cmp(&y.0)); let v: Vec<N> = v.into_iter().map(|x| x.0).collect(); V::Num(at(&v, &Rat::frac(1, 2)), l) }
            "MODE" => {
                let v = self.plain(a)?;
                let count = |x: &N| v.iter().filter(|y| *y == x).count();
                self.steps += (v.len() * v.len()) as u64;
                if v.len() > 5000 { return Err(self.fault(Fault::Number, say!("MODE looks at 5000 numbers at most here"))) }
                let most = v.iter().map(count).max().unwrap_or(0);
                if most < 2 { return Err(self.fault(Fault::Missing, say!("No number comes twice, so there is no most frequent one"))) }
                v.iter().find(|x| count(x) == most).cloned().map_or(V::Empty, V::n)
            }
            "LARGE" | "SMALL" => {
                let mut v = self.nums(&a[..1])?;
                v.sort_by(|x, y| if name == "SMALL" { x.0.cmp(&y.0) } else { y.0.cmp(&x.0) });
                let k = self.int(&a[1])?;
                match usize::try_from(k - 1).ok().and_then(|k| v.get(k)) { Some((n, l)) => V::Num(n.clone(), *l), None => return Err(self.fault(Fault::Number, say!("There are {n} numbers, and number {k} of them is asked for", n = v.len(), k))) }
            }
            "RANK" => {
                let x = self.n(&a[0])?;
                let up = match arg(2) { Some(o) => self.int(o)? != 0, None => false };
                let v = self.plain(&a[1..2])?;
                if !v.contains(&x) { return Err(self.fault(Fault::Missing, say!("{x} is not among the numbers", x = V::n(x).expr()))) }
                V::int(1 + v.iter().filter(|y| if up { y.cmp(&x).is_lt() } else { y.cmp(&x).is_gt() }).count() as i64)
            }
            "PERCENTILE" | "QUARTILE" => {
                let mut v = self.plain(&a[..1])?;
                if v.is_empty() { return self.none(name) }
                v.sort_by(N::cmp);
                let k = self.n(&a[1])?.rat();
                let k = if name == "QUARTILE" { &Rat::from(k.floor()) / &Rat::from(4) } else { k };
                if k.is_neg() || k > Rat::one() { return Err(self.fault(Fault::Number, if name == "QUARTILE" { say!("There are the quartiles 0 to 4") } else { say!("The share goes from 0 to 1") })) }
                V::n(at(&v, &k))
            }
            "VAR" | "VARP" | "STDEV" | "STDEVP" | "DEVSQ" | "AVEDEV" => {
                let v = self.plain(a)?;
                let less = i64::from(matches!(name, "VAR" | "STDEV"));
                let n = v.len() as i64 - less;
                if n < 1 { return self.none(name) }
                let m = mean(&v);
                if name == "AVEDEV" { let d: Vec<N> = v.iter().map(|x| { let d = x.sub(&m); if d.below() { d.neg() } else { d } }).collect(); return Ok(V::n(mean(&d))) }
                let s = v.iter().fold(N::int(0), |s, x| { let d = x.sub(&m); s.add(&d.mul(&d)) });
                if name == "DEVSQ" { return Ok(V::n(s)) }
                let s = s.div(&N::int(n)).unwrap_or(s);
                V::n(if name.starts_with("STDEV") { s.root().unwrap_or(s) } else { s })
            }
            "GEOMEAN" | "HARMEAN" => {
                let v = self.plain(a)?;
                if v.is_empty() || v.iter().any(|x| x.zero() || x.below()) { return Err(self.fault(Fault::Number, say!("Here every number has to be above 0"))) }
                if name == "HARMEAN" { let r: Vec<N> = v.iter().filter_map(|x| N::int(1).div(x)).collect(); return Ok(N::int(1).div(&mean(&r)).map_or(V::int(0), V::n)) }
                real((v.iter().map(|x| x.f().ln()).sum::<f64>() / v.len() as f64).exp())?
            }
            "CORREL" | "SLOPE" | "INTERCEPT" | "RSQ" | "FORECAST" => {
                let (y, x) = if name == "FORECAST" { (&a[1], &a[2]) } else { (&a[0], &a[1]) };
                let (y, x) = (y.clone().grid(), x.clone().grid());
                if y.len() != x.len() { return Err(self.fault(Fault::Missing, say!("The two ranges have different lengths, {a} and {b}", a = y.len(), b = x.len()))) }
                let mut p: Vec<(N, N)> = vec![];
                for k in 0..x.full().min(y.full()) { match (x.nth(k), y.nth(k)) { (V::Num(a, _), V::Num(b, _)) => p.push((a, b)), (V::Fault(f), _) | (_, V::Fault(f)) => return bad(f), _ => {} } }
                if p.len() < 2 { return self.none(name) }
                let (mx, my) = (mean(&p.iter().map(|p| p.0.clone()).collect::<Vec<_>>()), mean(&p.iter().map(|p| p.1.clone()).collect::<Vec<_>>()));
                let s = |f: &dyn Fn(&(N, N)) -> N| p.iter().fold(N::int(0), |s, p| s.add(&f(p)));
                let xy = s(&|p| p.0.sub(&mx).mul(&p.1.sub(&my)));
                let (xx, yy) = (s(&|p| p.0.sub(&mx).mul(&p.0.sub(&mx))), s(&|p| p.1.sub(&my).mul(&p.1.sub(&my))));
                let Some(b) = xy.div(&xx) else { return Err(self.fault(Fault::Div, say!("All values of x are the same"))) };
                let r = match name {
                    "SLOPE" => b,
                    "INTERCEPT" => my.sub(&b.mul(&mx)),
                    "FORECAST" => { let at = self.n(&a[0])?; my.add(&b.mul(&at.sub(&mx))) }
                    "RSQ" => match b.mul(&xy).div(&yy) { Some(r) => r, None => return bad(Fault::Div) },
                    _ => match xx.mul(&yy).root().and_then(|d| xy.div(&d)) { Some(r) => r, None => return bad(Fault::Div) },
                };
                V::n(r)
            }
            // ---------- finding ----------
            "VLOOKUP" | "HLOOKUP" => {
                let x = self.single(&a[0])?;
                let (g, down) = (a[1].clone().grid(), name == "VLOOKUP");
                let k = self.int(&a[2])?;
                let near = match arg(3) { Some(b) => { let b = self.single(b)?; self.truth(&b)? } None => a.get(3).is_none() };
                let wide = if down { g.cols } else { g.rows };
                if k < 1 || k as usize > wide { return Err(self.fault(Fault::Place, say!("The table has {n} columns or rows, and number {k} is asked for", n = wide, k))) }
                let line = Grid::column((0..if down { g.have.0 } else { g.have.1 }).map(|i| if down { g.at(i, 0) } else { g.at(0, i) }).collect());
                let i = self.look(&x, &line, if near { 1 } else { 0 }, name)?;
                if down { g.at(i, k as usize - 1) } else { g.at(k as usize - 1, i) }
            }
            "MATCH" => { let x = self.single(&a[0])?; let g = a[1].clone().grid(); if g.rows > 1 && g.cols > 1 { return Err(self.fault(Fault::Missing, say!("MATCH looks through one row or one column"))) } let t = match arg(2) { Some(t) => self.int(t)?, None => 1 }; V::int(self.look(&x, &g, t.signum(), name)? as i64 + 1) }
            "XLOOKUP" => {
                let x = self.single(&a[0])?;
                let (g, r) = (a[1].clone().grid(), a[2].clone().grid());
                if g.len() != r.len() { return Err(self.fault(Fault::Value, say!("Here the two ranges have to be equally long, and they are {a} and {b} long", a = g.len(), b = r.len()))) }
                if match arg(4) { Some(m) => self.int(m)? != 0, None => false } { return Err(self.fault(Fault::Value, say!("XLOOKUP looks only for the same value here"))) }
                let before = self.said.len();
                match (self.look(&x, &g, 0, name), arg(3)) { (Ok(i), _) => r.nth(i), (Err(V::Fault(Fault::Missing)), Some(d)) => { self.said.truncate(before); self.single(d)? } (Err(f), _) => return Err(f) }
            }
            "LOOKUP" => { let x = self.single(&a[0])?; let g = a[1].clone().grid(); let r = arg(2).map_or(g.clone(), |r| r.clone().grid()); let i = self.look(&x, &g, 1, name)?; r.nth(i) }
            "ROWS" => V::int(a[0].clone().grid().rows as i64),
            "COLUMNS" => V::int(a[0].clone().grid().cols as i64),
            "ADDRESS" => { let (r, c) = (self.int(&a[0])?, self.int(&a[1])?); if !(1..=1 << 20).contains(&r) || !(1..=1 << 14).contains(&c) { return bad(Fault::Value) } V::Text(format!("${}${r}", letters(c as usize - 1))) }
            // ---------- text ----------
            "LEN" => V::int(self.text(&a[0])?.chars().count() as i64),
            "LEFT" | "RIGHT" => {
                let t: Vec<char> = self.text(&a[0])?.chars().collect();
                let k = match arg(1) { Some(k) => self.int(k)?, None => 1 };
                if k < 0 { return bad(Fault::Value) }
                let k = t.len().min(usize::try_from(k).unwrap_or(usize::MAX));
                V::Text(if name == "LEFT" { &t[..k] } else { &t[t.len() - k..] }.iter().collect())
            }
            "MID" => { let t = self.text(&a[0])?; let (s, k) = (self.int(&a[1])?, self.int(&a[2])?); if s < 1 || k < 0 { return bad(Fault::Value) } V::Text(t.chars().skip(usize::try_from(s - 1).unwrap_or(usize::MAX)).take(usize::try_from(k).unwrap_or(usize::MAX)).collect()) }
            "UPPER" => V::Text(self.text(&a[0])?.to_uppercase()),
            "LOWER" => V::Text(self.text(&a[0])?.to_lowercase()),
            "PROPER" => { let mut on = false; V::Text(self.text(&a[0])?.chars().map(|c| { let r: String = if on { c.to_lowercase().collect() } else { c.to_uppercase().collect() }; on = c.is_alphabetic(); r }).collect()) }
            "TRIM" => V::Text(self.text(&a[0])?.split(' ').filter(|w| !w.is_empty()).collect::<Vec<_>>().join(" ")),
            "CONCAT" | "CONCATENATE" => { let mut s = String::new(); for x in a { for v in x.clone().grid().v { if let V::Fault(f) = v { return bad(f) } s += &v.text() } } self.held(s)? }
            "TEXTJOIN" => {
                let (d, skip) = (self.text(&a[0])?, { let b = self.single(&a[1])?; self.truth(&b)? });
                let mut s = vec![];
                for x in &a[2..] { for v in x.clone().grid().v { if let V::Fault(f) = v { return bad(f) } let t = v.text(); if !(skip && t.is_empty()) { s.push(t) } } }
                self.held(s.join(&d))?
            }
            "REPT" => { let (t, n) = (self.text(&a[0])?, self.int(&a[1])?); if n < 0 || t.len() as i64 * n > 32_767 { return bad(Fault::Value) } V::Text(t.repeat(n as usize)) }
            "SUBSTITUTE" => {
                let (t, x, y) = (self.text(&a[0])?, self.text(&a[1])?, self.text(&a[2])?);
                if x.is_empty() { return Ok(V::Text(t)) }
                if t.len().saturating_add(t.matches(&x[..]).count().saturating_mul(y.len())) > 100_000 { return self.held("x".repeat(100_001)) }
                match arg(3) { None => self.held(t.replace(&x, &y))?, Some(k) => { let k = self.int(k)?; if k < 1 { return bad(Fault::Value) } let at = t.match_indices(&x[..]).nth(k as usize - 1).map(|p| p.0); V::Text(at.map_or(t.clone(), |p| format!("{}{y}{}", &t[..p], &t[p + x.len()..]))) } }
            }
            "REPLACE" => { let t: Vec<char> = self.text(&a[0])?.chars().collect(); let (s, k, y) = (self.int(&a[1])?, self.int(&a[2])?, self.text(&a[3])?); if s < 1 || k < 0 { return bad(Fault::Value) } let i = t.len().min(usize::try_from(s - 1).unwrap_or(usize::MAX)); let j = t.len().min(i.saturating_add(usize::try_from(k).unwrap_or(usize::MAX))); V::Text(t[..i].iter().chain(y.chars().collect::<Vec<_>>().iter()).chain(&t[j..]).collect()) }
            "FIND" | "SEARCH" => {
                let (x, t) = (self.text(&a[0])?, self.text(&a[1])?);
                let s = match arg(2) { Some(s) => self.int(s)?, None => 1 };
                let t: Vec<char> = if name == "FIND" { t.chars().collect() } else { t.to_lowercase().chars().collect() };
                let k = usize::try_from(s - 1).ok().filter(|s| *s <= t.len()).and_then(|s| (s..=t.len()).find(|i| { let rest: String = t[*i..].iter().collect(); if name == "FIND" { rest.starts_with(&x) } else { wild(&format!("{x}*"), &rest) } }));
                match k { Some(k) => V::int(k as i64 + 1), None => return Err(self.fault(Fault::Value, say!("{x} does not stand in {t}", x = Expr::str(format!("\"{x}\"")), t = Expr::str(format!("\"{}\"", t.iter().collect::<String>()))))) }
            }
            "EXACT" => return yes(self.text(&a[0])? == self.text(&a[1])?),
            "VALUE" | "DATEVALUE" => { let v = self.single(&a[0])?; let (n, _) = self.num(&v)?; V::n(n) }
            "CHAR" => { let n = self.int(&a[0])?; match u32::try_from(n).ok().filter(|n| (1..128).contains(n) || (160..256).contains(n)).and_then(char::from_u32) { Some(c) => V::Text(c.into()), None => return bad(Fault::Value) } }
            "CODE" => { let t = self.text(&a[0])?; match t.chars().next().filter(|c| (*c as u32) < 128 || (160..256).contains(&(*c as u32))) { Some(c) => V::int(c as i64), None => return bad(Fault::Value) } }
            "TEXT" => { let v = self.single(&a[0])?; let f = self.text(&a[1])?; if matches!(&v, V::Text(t) if number(t.trim()).is_none() && dated(t.trim()).is_none()) { return Ok(v) } let n = self.num(&v)?.0; match format(&n, &f) { Some(t) => V::Text(t), None => return Err(self.fault(Fault::Value, say!("The pattern {f} is not known here. Patterns are, for example, 0.00 and #,##0 and 0% and yyyy-mm-dd", f = Expr::str(f)))) } }
            // ---------- days ----------
            "DATE" => { let (y, m, d) = (self.int(&a[0])?, self.int(&a[1])?, self.int(&a[2])?); if !(1900..10_000).contains(&y) { return Err(self.fault(Fault::Number, say!("Years go from 1900 to 9999 here, and {y} is none of them", y))) } if m.abs() > 100_000 || d.abs() > 10_000_000 { return bad(Fault::Number) } self.day(serial(y, m, d))? }
            "YEAR" | "MONTH" | "DAY" => { let (y, m, d) = self.ymd(&a[0])?; V::int(match name { "YEAR" => y, "MONTH" => m, _ => d }) }
            "WEEKDAY" => {
                self.ymd(&a[0])?;
                let n = self.int(&a[0])?;
                // Day 2 is a Monday in this way of counting
                match match arg(1) { Some(k) => self.int(k)?, None => 1 } { 1 => V::int((n - 1).rem_euclid(7) + 1), 2 => V::int((n - 2).rem_euclid(7) + 1), 3 => V::int((n - 2).rem_euclid(7)), _ => return Err(self.fault(Fault::Number, say!("The way of counting is 1, 2 or 3: from Sunday, from Monday, or from Monday as 0"))) }
            }
            "WEEKNUM" => {
                let y = self.ymd(&a[0])?.0;
                let (n, first) = (self.int(&a[0])?, serial(y, 1, 1));
                // Sunday is 1 of the numbers that leave no rest
                let k = match arg(1) { Some(k) => self.int(k)?, None => 1 };
                if !(1..3).contains(&k) { return Err(self.fault(Fault::Number, say!("The week begins with Sunday (1) or Monday (2) here; ISOWEEKNUM counts as calendars in Europe do"))) }
                V::int((n - first + (first - k).rem_euclid(7)) / 7 + 1)
            }
            "HOUR" | "MINUTE" | "SECOND" => {
                let n = self.n(&a[0])?;
                if n.below() { return bad(Fault::Number) }
                let s = seconds(&n).ok_or(V::Fault(Fault::Number))?;
                V::int(match name { "HOUR" => s / 3600 % 24, "MINUTE" => s / 60 % 60, _ => s % 60 })
            }
            "TIME" => {
                let (h, m, s) = (self.int(&a[0])?, self.int(&a[1])?, self.int(&a[2])?);
                if [h, m, s].iter().any(|x| x.abs() > 32_767) { return bad(Fault::Number) }
                let t = 3600 * h + 60 * m + s;
                if t < 0 { return bad(Fault::Number) }
                V::Num(N::Exact(Rat::frac(t % 86_400, 86_400)), Look::Time)
            }
            "ISOWEEKNUM" => { self.ymd(&a[0])?; let n = self.int(&a[0])?; let th = n - (n - 2).rem_euclid(7) + 3; let y = civil(th).map_or(1900, |c| c.0); V::int((th - serial(y, 1, 1)) / 7 + 1) }
            "EDATE" | "EOMONTH" => { let (y, m, d) = self.ymd(&a[0])?; let k = self.int(&a[1])?; if k.abs() > 100_000 { return bad(Fault::Number) } let last = month_days(y, m + k); self.day(serial(y, m + k, if name == "EDATE" { d.min(last) } else { last }))? }
            "DAYS" => { self.ymd(&a[0])?; self.ymd(&a[1])?; V::int(self.int(&a[0])? - self.int(&a[1])?) }
            "DATEDIF" => {
                let ((y, m, d), (v, n, e)) = (self.ymd(&a[0])?, self.ymd(&a[1])?);
                let days = self.int(&a[1])? - self.int(&a[0])?;
                if days < 0 { return Err(self.fault(Fault::Number, say!("The first day comes after the second"))) }
                let months = 12 * (v - y) + n - m - i64::from(e < d);
                match &self.text(&a[2])?.to_uppercase()[..] { "D" => V::int(days), "M" => V::int(months), "Y" => V::int(months / 12), "YM" => V::int(months % 12), _ => return Err(self.fault(Fault::Number, say!("The unit is Y, M, D or YM here"))) }
            }
            "NETWORKDAYS" | "WORKDAY" => {
                self.ymd(&a[0])?;
                let s = self.int(&a[0])?;
                let off: Vec<i64> = match arg(2) { Some(h) => self.plain(std::slice::from_ref(h))?.iter().filter_map(|n| n.rat().floor().to_i64()).collect(), None => vec![] };
                let work = |n: i64| (n - 2).rem_euclid(7) < 5 && !off.contains(&n);
                let k = self.int(&a[1])?;
                if name == "NETWORKDAYS" {
                    self.ymd(&a[1])?;
                    let (lo, hi) = (s.min(k), s.max(k));
                    self.steps += (hi - lo) as u64;
                    let n = (lo..=hi).filter(|n| work(*n)).count() as i64;
                    V::int(if k < s { -n } else { n })
                } else {
                    if k.abs() > 1_000_000 { return bad(Fault::Number) }
                    let (mut n, mut left) = (s, k.abs());
                    while left > 0 { n += k.signum(); if work(n) { left -= 1 } }
                    self.day(n)?
                }
            }
            // ---------- money ----------
            "PMT" | "PV" | "FV" | "NPER" | "RATE" | "IPMT" | "PPMT" | "SLN" => self.money(name, a, &|k| k < a.len() && !matches!(src[k], F::Nothing))?,
            "EFFECT" | "NOMINAL" => {
                let (r, n) = (self.f(&a[0])?, self.int(&a[1])?);
                if r <= 0.0 || n < 1 { return bad(Fault::Number) }
                let n = n as f64;
                V::Num(N::About(if name == "EFFECT" { (n * (r / n).ln_1p()).exp_m1() } else { n * (r.ln_1p() / n).exp_m1() }), Look::Percent)
            }
            "NPV" => {
                let r = self.n(&a[0])?.add(&N::int(1));
                if r.zero() { return bad(Fault::Div) }
                let (mut s, mut q) = (N::int(0), N::int(1));
                for x in self.plain(&a[1..])? { q = match q.div(&r) { Some(q) => q, None => return bad(Fault::Div) }; s = s.add(&x.mul(&q)) }
                V::n(s)
            }
            "IRR" => {
                let v: Vec<f64> = self.plain(&a[..1])?.iter().map(N::f).collect();
                let turns = v.iter().filter(|x| **x != 0.0).collect::<Vec<_>>().windows(2).filter(|w| (*w[0] > 0.0) != (*w[1] > 0.0)).count();
                if turns == 0 { return Err(self.fault(Fault::Number, say!("Money has to go out and to come back for a rate of return"))) }
                if turns > 1 { self.said.push((self.here, say!("The money changes its direction {n} times, so there may be more than one rate", n = turns))) }
                match root(&|r| v.iter().rev().fold(0.0, |s, x| s / (1.0 + r) + x)) { Some(r) => V::Num(N::About(r), Look::Percent), None => return Err(self.fault(Fault::Number, say!("No rate between -99 % and 1000 % was found"))) }
            }
            _ => return bad(Fault::Name),
        })
    }
    fn held(&mut self, s: String) -> Q {
        if s.len() > 100_000 { return Err(self.fault(Fault::Value, say!("The text is too long"))) }
        self.steps += s.len() as u64 / 64;
        Ok(V::Text(s))
    }
    fn day(&mut self, n: i64) -> Q {
        if civil(n).is_some() { Ok(V::date(n)) } else { Err(self.fault(Fault::Number, say!("Days are known from 1 March 1900 to the year 9999. Sheets count the ones before with a 29 February 1900 that never was"))) }
    }
    fn ymd(&mut self, a: &A) -> Q<(i64, i64, i64)> {
        let n = self.int(a)?;
        match civil(n) { Some(c) => Ok(c), None => { let v = self.single(a)?; Err(if n < FIRST && matches!(v, V::Empty) { self.fault(Fault::Number, say!("A date is needed, and the cell is empty")) } else { match self.day(n) { Err(f) => f, Ok(v) => v } }) } }
    }
    /// Sums, means and counts of the places where every condition holds.
    fn picked(&mut self, name: &str, v: Option<&A>, tests: &[A]) -> Q {
        if !tests.len().is_multiple_of(2) { return Err(self.fault(Fault::Value, say!("To every range belongs a condition"))) }
        let mut t: Vec<(Grid, Test)> = vec![];
        for p in tests.chunks(2) { let c = self.single(&p[1])?; t.push((p[0].clone().grid(), Test::of(&c))) }
        let g = v.map(|v| v.clone().grid());
        let first = (t[0].0.rows, t[0].0.cols);
        if t.iter().any(|x| (x.0.rows, x.0.cols) != first) || g.as_ref().is_some_and(|g| (g.rows, g.cols) != first) {
            return Err(self.fault(Fault::Value, say!("The ranges have to be equally large; the first is {a} by {b} cells", a = first.0, b = first.1)));
        }
        // An empty cell can fit too, so that a count goes to the end of the range if it is not a whole column
        let blank = t.iter().all(|x| x.1.holds(&V::Empty));
        let have = t.iter().map(|x| x.0.have).chain(g.iter().map(|g| g.have)).fold((0, 0), |s, h| (s.0.max(h.0), s.1.max(h.1)));
        self.steps += (have.0 * have.1 * t.len()) as u64;
        let (mut n, mut out, mut look) = (0usize, vec![], Look::Plain);
        for r in 0..have.0 { for c in 0..have.1 {
            if !t.iter().all(|(g, t)| t.holds(&g.at(r, c))) { continue }
            n += 1;
            match g.as_ref().map(|g| g.at(r, c)) { Some(V::Num(x, l)) => { if l != Look::Plain { look = l } out.push(x) } Some(V::Fault(f)) => return bad(f), _ => {} }
        } }
        if blank { n += first.0 * first.1 - have.0 * have.1 }
        Ok(match name {
            "COUNTIFS" => V::int(n as i64),
            "SUMIFS" => V::Num(out.iter().fold(N::int(0), |s, x| s.add(x)), look),
            "AVERAGEIFS" => { if out.is_empty() { return Err(self.fault(Fault::Div, say!("No cell fits the condition, so there is no mean"))) } V::Num(mean(&out), look) }
            "MINIFS" => V::Num(out.into_iter().min_by(N::cmp).unwrap_or(N::int(0)), look),
            _ => V::Num(out.into_iter().max_by(N::cmp).unwrap_or(N::int(0)), look),
        })
    }
    /// Where a value stands: 0 the same, 1 the last that is not larger, -1 the last that is not smaller.
    fn look(&mut self, x: &V, g: &Grid, kind: i64, name: &str) -> Q<usize> {
        let n = g.full();
        self.steps += n as u64;
        let missing = |e: &mut Self| Err(e.fault(Fault::Missing, say!("{x} is not found there", x = Expr::str(match x { V::Text(t) => format!("\"{t}\""), v => v.shown() }))));
        if kind == 0 {
            let t = match x { V::Text(t) => Test { op: b'=', to: V::Text(t.clone()) }, v => Test { op: b'=', to: v.clone() } };
            return (0..n).find(|k| { let v = g.nth(*k); std::mem::discriminant(&v) == std::mem::discriminant(x) && t.holds(&v) }).map_or_else(|| missing(self), Ok);
        }
        let alike: Vec<(usize, V)> = (0..n).map(|k| (k, g.nth(k))).filter(|v| std::mem::discriminant(&v.1) == std::mem::discriminant(x)).collect();
        let wrong = |o: std::cmp::Ordering| if kind > 0 { o.is_gt() } else { o.is_lt() };
        if alike.windows(2).any(|w| wrong(order(&w[0].1, &w[1].1))) {
            let s = if kind > 0 { say!("{n} takes the nearest value here and needs a sorted range, and this one is not sorted. For the same value write FALSE or 0 as the last argument", n = name) } else { say!("{n} needs a range that falls here, and this one does not", n = name) };
            return Err(self.fault(Fault::Missing, s));
        }
        alike.iter().rev().find(|v| !wrong(order(&v.1, x))).map_or_else(|| missing(self), |v| Ok(v.0))
    }
    fn index(&mut self, a: &[F]) -> Q<A> {
        let g = match self.eval(&a[0]) { A::One(v @ V::Fault(_)) => return Err(v), v => v.grid() };
        let mut k = |i: usize| -> Q<Option<usize>> { match a.get(i) { Some(F::Nothing) | None => Ok(None), Some(f) => { let v = self.one(f); let n = self.whole(&v)?; usize::try_from(n).map(Some).map_err(|_| V::Fault(Fault::Value)) } } };
        let (mut r, mut c) = (k(1)?, k(2)?);
        // One number is enough for one row
        if g.rows == 1 && a.len() == 2 { (r, c) = (Some(1), r) }
        let out = |n: usize, most: usize| n > most;
        let (r, c) = (r.unwrap_or(0), c.unwrap_or(if g.cols == 1 { 1 } else { 0 }));
        if out(r, g.rows) || out(c, g.cols) { return Err(self.fault(Fault::Place, say!("The range has {a} rows and {b} columns, and row {r}, column {c} is asked for", a = g.rows, b = g.cols, r, c))) }
        Ok(match (r, c) {
            (0, 0) => A::Many(g),
            (0, c) => A::Many(Grid { rows: g.rows, cols: 1, have: (g.have.0, 1), v: (0..g.have.0).map(|r| g.at(r, c - 1)).collect() }),
            (r, 0) => A::Many(Grid { rows: 1, cols: g.cols, have: (1, g.have.1), v: (0..g.have.1).map(|c| g.at(r - 1, c)).collect() }),
            (r, c) => A::One(g.at(r - 1, c - 1)),
        })
    }
    /// The same as SUM and its like, but other subtotals in the range are not counted again.
    fn subtotal(&mut self, a: &[F]) -> Q {
        let k = self.one(&a[0]);
        let k = self.whole(&k)?;
        let names = ["AVERAGE", "COUNT", "COUNTA", "MAX", "MIN", "PRODUCT", "STDEV", "STDEVP", "SUM", "VAR", "VARP"];
        let Some(n) = usize::try_from(k % 100 - 1).ok().and_then(|i| names.get(i)).filter(|_| k < 200) else { return Err(self.fault(Fault::Value, say!("SUBTOTAL takes a number from 1 to 11 first; 9 is the sum"))) };
        let sheet = self.sheet;
        let own = |r: usize, c: usize| match sheet.at(r, c) { crate::engine::What::Formula(f) => { let mut b = false; f.each(&mut |f| b |= matches!(f, F::Call(n, _) if n == "SUBTOTAL")); b } _ => false };
        let mut v = vec![];
        for f in &a[1..] {
            let mut x = self.eval(f);
            match (f, &mut x) {
                (F::Range(p, _), A::Many(g)) => for i in 0..g.v.len() { if own(p.row + i / g.have.1, p.col + i % g.have.1) { g.v[i] = V::Empty } },
                (F::Cell(p), x) if own(p.row, p.col) => *x = A::One(V::Empty),
                _ => {}
            }
            v.push(x);
        }
        self.run(n, &a[1..], &v)
    }
    fn money(&mut self, name: &str, a: &[A], has: &dyn Fn(usize) -> bool) -> Q {
        let mut x = [0.0; 6];
        for (k, x) in x.iter_mut().enumerate() { if has(k) { *x = self.f(&a[k])? } }
        if name == "SLN" { let (c, s, n) = (self.n(&a[0])?, self.n(&a[1])?, self.n(&a[2])?); return c.sub(&s).div(&n).map_or_else(|| bad(Fault::Div), |n| Ok(V::n(n))) }
        // How much 1 grows to, less 1: exact enough also for small rates
        let grow = |r: f64, n: f64| (n * r.ln_1p()).exp_m1();
        // How much n payments of 1 grow to
        let sum = |r: f64, n: f64, t: f64| if r == 0.0 { n } else { (1.0 + r * t) * grow(r, n) / r };
        let pmt = |r: f64, n: f64, pv: f64, fv: f64, t: f64| -(pv * (grow(r, n) + 1.0) + fv) / sum(r, n, t);
        let fv = |r: f64, n: f64, p: f64, pv: f64, t: f64| -(pv * (grow(r, n) + 1.0) + p * sum(r, n, t));
        let due = |t: f64| if t == 0.0 { 0.0 } else { 1.0 };
        if name != "RATE" && x[0] <= -1.0 { return Err(self.fault(Fault::Number, say!("The rate has to be above -100 %"))) }
        let y = match name {
            "PMT" => { if x[1] == 0.0 { return bad(Fault::Number) } pmt(x[0], x[1], x[2], x[3], due(x[4])) }
            "FV" => fv(x[0], x[1], x[2], x[3], due(x[4])),
            "PV" => -(x[3] + x[2] * sum(x[0], x[1], due(x[4]))) / (grow(x[0], x[1]) + 1.0),
            "NPER" => {
                let (r, p, pv, f, t) = (x[0], x[1], x[2], x[3], due(x[4]));
                if r == 0.0 { if p == 0.0 { return bad(Fault::Div) } -(pv + f) / p } else { let k = p * (1.0 + r * t) / r; let q = (k - f) / (k + pv); if q <= 0.0 || !q.is_finite() { return Err(self.fault(Fault::Number, say!("With this payment the end is never reached: it does not even pay the interest, or a sign is wrong"))) } q.ln() / r.ln_1p() }
            }
            "RATE" => {
                let (n, p, pv, f, t) = (x[0], x[1], x[2], x[3], due(x[4]));
                match root(&|r| (pv * (grow(r, n) + 1.0) + p * sum(r, n, t) + f) / (grow(r, n) + 1.0).max(1.0)) { Some(r) => return Ok(V::Num(N::About(r), Look::Percent)), None => return Err(self.fault(Fault::Number, say!("No rate fits. Money that goes out has a minus, and money that comes in has none"))) }
            }
            _ => {
                let (r, k, n, pv, f, t) = (x[0], x[1], x[2], x[3], x[4], due(x[5]));
                if k < 1.0 || k > n { return Err(self.fault(Fault::Number, say!("The number of the payment goes from 1 to {n}", n = V::n(N::About(n)).shown()))) }
                let p = pmt(r, n, pv, f, t);
                let i = if t == 1.0 && k == 1.0 { 0.0 } else { fv(r, k - 1.0, p, pv, t) * r / (1.0 + r * t) };
                if name == "IPMT" { i } else { p - i }
            }
        };
        real(y)
    }
}
fn real(y: f64) -> Q {
    if y.is_finite() { Ok(V::n(N::About(y))) } else { bad(Fault::Number) }
}
fn mean(v: &[N]) -> N {
    let s = v.iter().fold(N::int(0), |s, x| s.add(x));
    s.div(&N::int(v.len() as i64)).unwrap_or(s)
}
/// Between two of the sorted numbers on a straight line, with both ends counted.
fn at(v: &[N], k: &Rat) -> N {
    let p = k * &Rat::from(v.len() as i64 - 1);
    let i = p.floor().to_i64().unwrap_or(0) as usize;
    let part = &p - &Rat::from(i as i64);
    let Some(next) = v.get(i + 1).filter(|_| !part.is_zero()) else { return v[i].clone() };
    v[i].add(&next.sub(&v[i]).mul(&N::Exact(part)))
}
/// A number in whole steps, away from 0 or towards it.
fn steps(x: &Rat, step: &Rat, up: bool) -> Rat {
    let q = &x.abs() / step;
    let q = Rat::from(if up { -(-&q).floor() } else { q.floor() });
    let r = &q * step;
    if x.is_neg() { -&r } else { r }
}
/// Where a rate makes this 0: the place nearest to 0 where it changes its sign.
fn root(f: &dyn Fn(f64) -> f64) -> Option<f64> {
    // Steps that grow away from 0, first the usual rates and then the rare ones
    let grid: Vec<f64> = (0..=400).map(|k| 10.0 * (k as f64 / 400.0).powi(4)).collect();
    let below: Vec<f64> = (0..=200).map(|k| -0.99 * (k as f64 / 200.0).powi(3)).collect();
    let hit = |g: &[f64]| g.windows(2).find(|w| { let (a, b) = (f(w[0]), f(w[1])); a.is_finite() && b.is_finite() && (a == 0.0 || (a < 0.0) != (b < 0.0)) }).map(|w| (w[0], w[1]));
    let (p, q) = (hit(&grid), hit(&below));
    let (mut a, mut b) = match (p, q) { (Some(p), Some(q)) => if p.0 <= -q.0 { p } else { q }, (p, q) => p.or(q)? };
    if f(a) == 0.0 { return Some(a) }
    let s = f(a) < 0.0;
    for _ in 0..200 { let m = (a + b) / 2.0; if (f(m) < 0.0) == s { a = m } else { b = m } }
    Some((a + b) / 2.0)
}
/// A few patterns that are used most: 0.00, #,##0.0, 0%, $#,##0.00, and dates.
pub fn format(n: &N, p: &str) -> Option<String> {
    let l = p.to_lowercase();
    if let Some((h, rest)) = l.split_once(':').filter(|x| matches!(x.0, "h" | "hh" | "[h]")) {
        let s = seconds(n).filter(|s| *s >= 0)?;
        let t = if h == "[h]" { s / 3600 } else { s / 3600 % 24 };
        let t = if h == "hh" { format!("{t:02}") } else { t.to_string() };
        return match rest { "mm" => Some(format!("{t}:{:02}", s / 60 % 60)), "mm:ss" => Some(format!("{t}:{:02}:{:02}", s / 60 % 60, s % 60)), _ => None };
    }
    if l.contains(['y', 'd']) || l.contains("mm") {
        let days = n.rat().floor().to_i64()?;
        let (y, m, d) = civil(days)?;
        let big = |t: &str| { let mut c = t.chars(); c.next().map(|x| x.to_uppercase().collect::<String>() + c.as_str()).unwrap_or_default() };
        let week = ["monday", "tuesday", "wednesday", "thursday", "friday", "saturday", "sunday"][(days - 2).rem_euclid(7) as usize];
        let (mut out, mut rest) = (String::new(), &l[..]);
        while let Some(c) = rest.chars().next() {
            let k = rest.len() - rest.trim_start_matches(c).len();
            match (c, k / c.len_utf8()) {
                ('y', 4) => out += &y.to_string(),
                ('y', 2) => out += &format!("{:02}", y % 100),
                ('m', 1) => out += &m.to_string(),
                ('m', 2) => out += &format!("{m:02}"),
                ('m', 3) => out += &big(&month(m)[..3]),
                ('m', 4) => out += &big(month(m)),
                ('d', 1) => out += &d.to_string(),
                ('d', 2) => out += &format!("{d:02}"),
                ('d', 3) => out += &big(&week[..3]),
                ('d', 4) => out += &big(week),
                ('-' | '/' | '.' | ' ' | ',', _) => out += &rest[..k],
                _ => return None,
            }
            rest = &rest[k..];
        }
        return Some(out);
    }
    let (front, u) = match p.chars().next()? { c @ ('$' | '\u{20ac}' | '\u{a3}') => (c.to_string(), &p[c.len_utf8()..]), _ => (String::new(), p) };
    let (u, share) = u.strip_suffix('%').map_or((u, false), |u| (u, true));
    let (a, b) = u.split_once('.').unwrap_or((u, ""));
    let group = a == "#,##0" || a == "#,###";
    if !group && (a.is_empty() || !a.bytes().all(|c| c == b'0') && a != "#") || !b.bytes().all(|c| c == b'0') || b.len() > 15 || u.ends_with('.') { return None }
    let r = n.rat();
    let r = if share { &r * &Rat::from(100) } else { r };
    let t = fixed(&r.abs(), b.len() as i64);
    let zeros = a.len().saturating_sub(t.split('.').next().unwrap_or("").len());
    let t = if group { thousands(&t) } else { "0".repeat(if a == "#" { 0 } else { zeros }) + &t };
    let neg = r.is_neg() && t.contains(|c: char| c.is_ascii_digit() && c != '0');
    Some(format!("{}{front}{t}{}", if neg { "-" } else { "" }, if share { "%" } else { "" }))
}
/// Does a sheet read a power in it in another way than Quod? =-2^2 is 4 there, and =2^3^2 is 64.
pub fn turned(f: &F) -> bool {
    let mut b = false;
    f.each(&mut |f| b |= matches!(f, F::Two(crate::parse::Op::Pow, a, _) if matches!(**a, F::Neg(_) | F::Two(crate::parse::Op::Pow, ..))));
    b
}
