//! Tables and sums of whole numbers, and of machine numbers such as `N[Sin[i j]]`, without a call for each part of each element.
//! Only what has one meaning in any case goes this way: arithmetic with whole numbers that fit into a machine word, and
//! functions whose machine number is found by rigorous bounds, as in `digits`. At the first thing that is different the whole
//! loop goes the ordinary way.
use super::*;
use crate::arithmetic::digits;
use quod_num::{work::with_prec, RealBall};

/// Fewer rounds are not worth it.
const LEAST: u64 = 8;
const DEEP: usize = 16;

enum Step {
    Var,
    Put(i64),
    Plus(usize),
    Times(usize),
    Power(u32),
    Mod,
}
/// What is done at last with the whole number.
#[derive(Clone, Copy)]
enum Last {
    Stay,
    Machine,
    Of(fn(&RealBall) -> RealBall),
    /// The sine, or the cosine as the sine a quarter of a turn later.
    Wave(u64),
}
pub(super) struct Swift {
    steps: Vec<Step>,
    last: Last,
}
impl Swift {
    fn at(&self, x: i64) -> Option<i64> {
        let (mut s, mut n) = ([0i64; DEEP], 0);
        for t in &self.steps {
            match t {
                Step::Var | Step::Put(_) => {
                    *s.get_mut(n)? = if let Step::Put(v) = t { *v } else { x };
                    n += 1;
                }
                Step::Plus(k) | Step::Times(k) => {
                    let plus = matches!(t, Step::Plus(_));
                    let mut v = s[n - k];
                    for y in &s[n - k + 1..n] {
                        v = if plus { v.checked_add(*y)? } else { v.checked_mul(*y)? };
                    }
                    n -= k - 1;
                    s[n - 1] = v;
                }
                Step::Power(k) => s[n - 1] = s[n - 1].checked_pow(*k)?,
                Step::Mod => {
                    n -= 1;
                    if s[n] <= 0 {
                        return None;
                    }
                    s[n - 1] = s[n - 1].rem_euclid(s[n]);
                }
            }
        }
        (n == 1).then_some(s[0])
    }
}
/// 2/Pi times 2^192 in words, the lowest first, and Pi/2 times 2^127.
fn circle() -> &'static ([u64; 3], u128) {
    static OF: std::sync::OnceLock<([u64; 3], u128)> = std::sync::OnceLock::new();
    OF.get_or_init(|| {
        let whole = |r: quod_num::Rat| -> [u64; 3] {
            let (mut n, base) = (r.floor(), quod_num::Int::ONE.shl(32));
            let mut w = [0u64; 6];
            for d in &mut w {
                let (q, r) = n.div_floor(&base);
                *d = r.to_i64().expect("32 bits") as u64;
                n = q;
            }
            [w[0] | w[1] << 32, w[2] | w[3] << 32, w[4] | w[5] << 32]
        };
        with_prec(300, || {
            let pi = quod_num::rball::pi();
            let mid = |b: &RealBall, k: i64| b.mul_2k(k).mid_rat().expect("finite");
            let turn = whole(mid(&(&RealBall::from(2) / &pi), 192));
            let p = whole(mid(&pi, 126));
            (turn, p[0] as u128 | (p[1] as u128) << 64)
        })
    })
}
fn high(a: u128, b: u128) -> u128 {
    let (a1, a0, b1, b0) = (a >> 64, a as u64 as u128, b >> 64, b as u64 as u128);
    let (m, n) = (a1 * b0, a0 * b1);
    let low = (a0 * b0 >> 64) + (m as u64 as u128) + (n as u64 as u128);
    a1 * b1 + (m >> 64) + (n >> 64) + (low >> 64)
}
/// The machine number nearest to the sine of `n` and `quarter` right angles more, with fixed point numbers of 128 bits. All
/// that is cut off is less than 2^-119 in sum, and the last step allows for 2^-113. `None`: that is not enough to know it.
fn wave(n: i64, quarter: u64) -> Option<f64> {
    let (turn, right) = circle();
    // n 2/Pi, its whole part modulo 4 and 128 bits of its fraction. The constant is off by 2^-192 at most, n is below 2^63
    let (m, mut carry) = (n.unsigned_abs(), 0u128);
    let mut w = [0u64; 4];
    for (d, t) in w.iter_mut().zip(turn) {
        carry += m as u128 * *t as u128;
        *d = carry as u64;
        carry >>= 64;
    }
    w[3] = carry as u64;
    let (mut q, mut f) = (w[3] & 3, (w[2] as u128) << 64 | w[1] as u128);
    // The sine of a negative angle
    if n < 0 {
        (q, f) = if f == 0 { (q.wrapping_neg() & 3, 0) } else { (!q & 3, f.wrapping_neg()) };
    }
    let mut below = false;
    if f >> 127 == 1 {
        (q, f, below) = (q + 1, f.wrapping_neg(), true);
    }
    q = (q + quarter) & 3;
    // The angle from the nearest multiple of a right angle, times 2^128, is below Pi/4
    let t = high(f, *right) << 1;
    let (s, cosine) = (high(t, t), q & 1 == 1);
    // 1 - s/(a b) (1 - s/(c d) (...)), times 2^127
    let one = 1u128 << 127;
    let mut v = one;
    for k in (1..=14u128).rev() {
        let d = if cosine { (2 * k - 1) * (2 * k) } else { 2 * k * (2 * k + 1) };
        v = one - high(high(s, v), RECIPROCAL[d as usize]);
    }
    let v = if cosine { v } else { high(v, t) };
    let off = 1u128 << 14;
    let (lo, hi) = ((v.checked_sub(off)?) as f64, (v + off) as f64);
    let minus = (q >> 1 == 1) != (below && !cosine);
    (lo == hi).then(|| if minus { -lo } else { lo } * 2f64.powi(-127))
}
/// 2^128 divided by the place.
static RECIPROCAL: [u128; 900] = {
    let mut r = [0; 900];
    let mut k = 2;
    while k < 900 {
        r[k] = u128::MAX / k as u128;
        k += 1;
    }
    r
};
/// The machine number nearest to `f[n]`, if 80 bits are enough to know it.
fn nearest(f: fn(&RealBall) -> RealBall, n: i64) -> Option<f64> {
    // Exact values have rules of their own.
    if n == 0 || n == 1 {
        return None;
    }
    let v = with_prec(80, || f(&RealBall::from(n)));
    digits::rounded(&v)
}
impl Kernel {
    /// The same for all rounds: the body as steps. `None` if there is anything else in it.
    fn swift(&self, body: &Expr, var: Option<Sym>) -> Option<Swift> {
        let (mut e, mut last) = (body, Last::Stay);
        if let ([x], Some(sym::N)) = (e.args(), e.head_sym()) {
            (e, last) = (x, Last::Machine);
            self.plain_head(sym::N)?;
            if let ([y], Some(h)) = (x.args(), x.head_sym()) {
                let f = match h {
                    _ if h.serial() != 0 => None,
                    sym::SIN => Some(Last::Wave(0)),
                    sym::COS => Some(Last::Wave(1)),
                    sym::LOG => Some(Last::Of(RealBall::ln)),
                    _ if h.name() == "ArcTan" => Some(Last::Of(RealBall::atan)),
                    _ => None,
                };
                if let Some(f) = f {
                    self.plain_head(h)?;
                    (e, last) = (y, f);
                }
            }
        }
        let mut steps = vec![];
        self.steps(e, var, 0, &mut steps)?;
        Some(Swift { steps, last })
    }
    /// Nobody has defined anything for it.
    fn plain_head(&self, h: Sym) -> Option<()> {
        (self.defs.get(h).is_none() && self.reg.get(h).is_some()).then_some(())
    }
    fn steps(&self, e: &Expr, var: Option<Sym>, deep: usize, out: &mut Vec<Step>) -> Option<()> {
        if deep > DEEP || out.len() > 64 {
            return None;
        }
        if let Some(n) = e.as_i64() {
            out.push(Step::Put(n));
            return Some(());
        }
        if e.as_sym().is_some() {
            if var.is_some() && self.name(e) == var {
                out.push(Step::Var);
                return Some(());
            }
            // The variable of an outer loop, or any other name that stands for a whole number and for nothing else.
            let mut x = e.clone();
            for _ in 0..3 {
                let (v, p) = self.quick(&x).filter(|v| v.1.is_none())?;
                if let Some(n) = v.as_i64() {
                    debug_assert!(p.is_none());
                    out.push(Step::Put(n));
                    return Some(());
                }
                if v == x || v.as_sym().is_none() {
                    return None;
                }
                x = v;
            }
            return None;
        }
        let (h, a) = (e.head_sym()?, e.args());
        let step = match h {
            sym::PLUS if a.len() > 1 => Step::Plus(a.len()),
            sym::TIMES if a.len() > 1 => Step::Times(a.len()),
            sym::POWER if a.len() == 2 => Step::Power(a[1].as_i64().filter(|n| (1..64).contains(n))? as u32),
            _ if h.serial() == 0 && h.name() == "Mod" && a.len() == 2 => Step::Mod,
            _ => return None,
        };
        self.plain_head(h)?;
        let a = if matches!(step, Step::Power(_)) { &a[..1] } else { a };
        a.iter().try_for_each(|x| self.steps(x, var, deep + 1, out))?;
        out.push(step);
        Some(())
    }
    /// `s += f[i]` in all rounds of a `Do`, where `s` is a whole number that `f` does not use: what is added in all.
    pub(super) fn added(&mut self, body: &Expr, var: Option<Sym>, it: &Iter, n: u64) -> R<Option<Expr>> {
        let (s, f) = match (body.args(), body.head_sym()) {
            ([s, f], Some(h)) if h.serial() == 0 && h.name() == "AddTo" => (s, f.clone()),
            ([s, f], Some(sym::SET)) => match f.args_if(sym::PLUS) {
                Some(a) if a.len() > 1 && a.contains(s) => {
                    let k = a.iter().position(|x| x == s).expect("it is there");
                    let rest: Vec<Expr> = a.iter().enumerate().filter(|(j, _)| *j != k).map(|x| x.1.clone()).collect();
                    (s, if rest.len() == 1 { rest[0].clone() } else { Expr::of(sym::PLUS, rest) })
                }
                _ => return Ok(None),
            },
            _ => return Ok(None),
        };
        let Some(name) = self.name(s).filter(|x| Some(*x) != var) else { return Ok(None) };
        // Under no other name does `f` use it either. What it is now has to be a whole number: others may be rounded.
        let (uses, whole) = (f.any(&mut |t| self.name(t) == Some(name)), self.steps(&Expr::symbol(name), None, 0, &mut vec![]).is_some());
        if uses || !whole || self.plain_head(sym::PLUS).is_none() {
            return Ok(None);
        }
        let base = self.vals.len();
        if !self.swiftly(&f, var, it, n)? {
            return Ok(None);
        }
        let mut sum = Some(0i64);
        for v in self.vals.drain(base..) {
            sum = sum.and_then(|s| s.checked_add(v.as_i64()?));
        }
        self.vprov.truncate(base);
        Ok(sum.map(|n| Expr::call("AddTo", vec![s.clone(), Expr::from(n)])))
    }
    /// All rounds at once, if that is possible: the elements are then on the stack.
    pub(super) fn swiftly(&mut self, body: &Expr, var: Option<Sym>, it: &Iter, n: u64) -> R<bool> {
        let Iter::Int { next, end, step } = it else { return Ok(false) };
        if n < LEAST {
            return Ok(false);
        }
        let Some(p) = self.swift(body, var) else { return Ok(false) };
        let (base, mut x) = (self.vals.len(), *next);
        let machine = !matches!(p.last, Last::Stay);
        self.vals.reserve(n as usize);
        for k in 0..n {
            if k % 256 == 0 {
                self.cx.spend(8 * (n - k).min(256) * if matches!(p.last, Last::Of(_)) { 4 } else { 1 })?;
            }
            let v = p.at(x).and_then(|v| match p.last {
                Last::Stay => Some(Expr::from(v)),
                Last::Machine => Some(Expr::real(v as f64)),
                Last::Wave(_) if v == 0 => None,
                Last::Wave(k) => wave(v, k).or_else(|| nearest(if k == 0 { RealBall::sin } else { RealBall::cos }, v)).map(Expr::real),
                Last::Of(f) => nearest(f, v).map(Expr::real),
            });
            let Some(v) = v else {
                self.vals.truncate(base);
                return Ok(false);
            };
            self.vals.push(v);
            if k + 1 < n {
                x += step;
            }
        }
        debug_assert!(if *step > 0 { x <= *end } else { x >= *end });
        let of = if machine { self.cx.machine.clone() } else { Prov::NONE };
        self.vprov.resize(base + n as usize, of);
        Ok(true)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::session as kernel;

    #[test]
    fn waves() {
        let mut n = 1i64;
        for k in 0..6000i64 {
            // Small ones, and large ones of all sizes
            let x = if k < 3000 { k + 2 } else { n = n.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); n >> (k % 62) };
            for x in [x, -x] {
                for (q, f) in [(0, RealBall::sin as fn(&RealBall) -> RealBall), (1, RealBall::cos)] {
                    if x.unsigned_abs() < 2 { continue; }
                    let want = with_prec(200, || digits::rounded(&f(&RealBall::from(x))));
                    let got = wave(x, q);
                    assert!(got == want || got.is_none() && k >= 3000, "{x} {q}: {got:?} {want:?}");
                }
            }
        }
        // Near multiples of a right angle, where there are fewer digits
        for x in [11, 22, 355, 710, 103993, 104348, 245850922, 6167950454, 411557987, 3083975227] {
            for (q, f) in [(0, RealBall::sin as fn(&RealBall) -> RealBall), (1, RealBall::cos)] {
                assert!(wave(x, q).is_none_or(|v| Some(v) == with_prec(200, || digits::rounded(&f(&RealBall::from(x))))), "{x}");
            }
        }
    }
    /// What goes this way gives the same as what does not: a loop over the same numbers as a list goes the ordinary way.
    #[test]
    fn the_same_as_step_by_step() {
        for body in ["i^2 - 3 i + 7", "Mod[i^3 - 50, 7]", "Mod[i, i - 5]", "N[Sin[i]]", "N[Sin[i - 10]]", "N[Cos[3 i - 2]]", "N[Log[i]]", "N[Log[i - 4]]", "N[ArcTan[i - 9]]", "N[i^2/3]", "N[i^11]", "i^40", "3^i", "a i", "N[2 i]", "-i", "i", "5", "If[i > 3, i, 0]", "N[Sin[10^17 i]]", "9223372036854775807 - i", "9223372036854775800 + i"] {
            for (r, l) in [("20", "Range[20]"), ("-12, 30, 3", "Range[-12, 30, 3]"), ("15, 1, -1", "Range[15, 1, -1]")] {
                let ask = |q: String| {
                    let r = kernel().input(&q).unwrap();
                    (r.value().map(|e| format!("{e:?}")).map_err(|r| r.text.clone()), format!("{:?}", r.grade()))
                };
                assert_eq!(ask(format!("Table[{body}, {{i, {r}}}]")), ask(format!("Table[{body}, {{i, {l}}}]")), "{body} {r}");
                assert_eq!(ask(format!("Sum[{body}, {{i, {r}}}]")), ask(format!("Sum[{body}, {{i, {l}}}]")), "{body} {r}");
            }
        }
        let ask = |q: &str| kernel().input(q).unwrap().value().unwrap().to_string();
        assert_eq!(ask("Table[N[Sin[i j]], {i, 9}, {j, 9}] == Table[N[Sin[i j]], {i, Range[9]}, {j, Range[9]}]"), "True");
        assert_eq!(ask("Table[i + j, {i, 2}, {j, i, 9}]"), ask("Table[i + j, {i, 2}, {j, Range[i, 9]}]"));
for (q, want) in [
            ("s = 4; Do[s += i^2, {i, 20}]; s", "2874"),
            ("s = 4; i = 8; Do[s += i j, {i, 9}, {j, i, 9}]; {s, i}", "{1159, 8}"),
            ("s = 4; Do[s += s i, {i, 9}]; s", "14515200"),
            ("Module[{s = 0, n = 2}, Do[s = s + n k^2, {k, 20}]; s]", "5740"),
            ("f[t_] := Module[{s = 1}, Do[s = i + s + t, {i, 9}]; s]; f[2]", "64"),
            ("s = 1; n := s; Do[s += n, {i, 9}]; s", "512"),
            ("s = 1.5; Do[s += i, {i, 9}]; s", "46.5"),
            ("s = a; Do[s += i, {i, 9}]; s", "45 + a"),
            ("s = 9223372036854775800; Do[s += i, {i, 9}]; s", "9223372036854775845"),
            ("s = 1; f[] := Do[s += i, {i, 9}]; {f[], s}", "{Null, 46}"),
        ] {
            assert_eq!(ask(q), ask(want), "{q}");
        }
        assert_eq!(ask("Module[{i, n = 4}, Table[i n, {i, 9}]]"), "{4, 8, 12, 16, 20, 24, 28, 32, 36}");
        assert_eq!(ask("i = 3; n = i; {Table[i + n, {i, 9}], i}"), "{{4, 5, 6, 7, 8, 9, 10, 11, 12}, 3}");
    }
}
