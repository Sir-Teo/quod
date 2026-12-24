//! `Factor[p, Extension -> a]`: factors whose coefficients may have the roots in `a`, by Trager's method. The product of all
//! conjugates of a polynomial has rational coefficients; its rational factors, put together with the polynomial again, give
//! those over the roots.
use crate::decimals::elements;
use quod_expr::{sym, Expr};
use quod_kernel::{Cx, Kind, Out, Stop};
use quod_num::Rat;
use quod_poly::{convert::{self, Gens}, factor_full, Poly};

/// The numbers that are sums of products of the roots `gens` with rational coefficients: root `i` is `value^(1/size)`, and
/// `value` is -1 with size 2 for `I`. An element lists the coefficients of the products, the first root counting fastest.
struct Field {
    gens: Vec<(Rat, usize)>,
}
type El = Vec<Rat>;
/// Coefficients, the constant one first, and the last one not 0.
type P = Vec<El>;
impl Field {
    fn dim(&self) -> usize {
        self.gens.iter().map(|g| g.1).product()
    }
    fn of(&self, r: Rat) -> El {
        let mut v = vec![Rat::zero(); self.dim()];
        v[0] = r;
        v
    }
    /// Root `i`.
    fn root(&self, i: usize) -> El {
        let mut v = self.of(Rat::zero());
        v[self.gens[..i].iter().map(|g| g.1).product::<usize>()] = Rat::one();
        v
    }
    fn mul(&self, a: &El, b: &El) -> El {
        let mut r = self.of(Rat::zero());
        for (i, x) in a.iter().enumerate().filter(|x| !x.1.is_zero()) {
            for (j, y) in b.iter().enumerate().filter(|y| !y.1.is_zero()) {
                let (mut i, mut j, mut at, mut step, mut c) = (i, j, 0, 1, x * y);
                for (value, size) in &self.gens {
                    let e = i % size + j % size;
                    if e >= *size {
                        c = &c * value;
                    }
                    at += e % size * step;
                    (i, j, step) = (i / size, j / size, step * size);
                }
                r[at] = &r[at] + &c;
            }
        }
        r
    }
    /// The matrix of multiplying by `a`, one row for each product of roots that it is applied to.
    fn matrix(&self, a: &El) -> Vec<El> {
        (0..self.dim()).map(|k| {
            let mut e = self.of(Rat::zero());
            e[k] = Rat::one();
            self.mul(a, &e)
        }).collect()
    }
    /// The product of all conjugates.
    fn norm(&self, a: &El) -> Rat {
        let mut m = self.matrix(a);
        let mut d = Rat::one();
        for k in 0..m.len() {
            let Some(p) = (k..m.len()).find(|i| !m[*i][k].is_zero()) else { return Rat::zero() };
            if p != k {
                m.swap(p, k);
                d = -d;
            }
            d = &d * &m[k][k];
            clear(&mut m, k, k + 1);
        }
        d
    }
    /// 1/a. `None` for 0.
    fn inverse(&self, a: &El) -> Option<El> {
        // Rows are images, so that the combination of rows that gives 1 is wanted: the matrix beside the unit matrix.
        let n = self.dim();
        let mut m = self.matrix(a);
        for (i, r) in m.iter_mut().enumerate() {
            r.extend((0..n).map(|j| Rat::from((i == j) as i64)));
        }
        for k in 0..n {
            let p = (k..n).find(|i| !m[*i][k].is_zero())?;
            m.swap(p, k);
            let one = m[k][k].recip();
            m[k].iter_mut().for_each(|x| *x = &*x * &one);
            clear(&mut m, k, 0);
        }
        Some(m[0][n..].to_vec())
    }
    fn write(&self, a: &El) -> Expr {
        let mut sum = vec![];
        for (k, c) in a.iter().enumerate().filter(|c| !c.1.is_zero()) {
            let (mut k, mut v) = (k, vec![Expr::rat(c.clone())]);
            for (value, size) in &self.gens {
                v.push(power(Expr::rat(value.clone()), k % size, *size));
                k /= size;
            }
            sum.push(Expr::of(sym::TIMES, v));
        }
        Expr::of(sym::PLUS, sum)
    }
}
fn power(b: Expr, n: usize, of: usize) -> Expr {
    if n == 0 { Expr::from(1) } else { Expr::fn2(sym::POWER, b, Expr::frac(n as i64, of as i64)) }
}
/// Take the row `k` from all rows from `from` on, so that they have a 0 in its column.
fn clear(m: &mut [El], k: usize, from: usize) {
    let row = m[k].clone();
    for (i, r) in m.iter_mut().enumerate().skip(from) {
        if i == k || r[k].is_zero() {
            continue;
        }
        let f = &r[k] / &row[k];
        r.iter_mut().zip(&row).for_each(|(x, y)| *x = &*x - &(&f * y));
    }
}

// ---------- polynomials ----------
fn cut(mut p: P) -> P {
    while p.last().is_some_and(|c| c.iter().all(|x| x.is_zero())) {
        p.pop();
    }
    p
}
fn times(k: &Field, a: &P, b: &P) -> P {
    if a.is_empty() || b.is_empty() {
        return vec![];
    }
    let mut r = vec![k.of(Rat::zero()); a.len() + b.len() - 1];
    for (i, x) in a.iter().enumerate() {
        for (j, y) in b.iter().enumerate() {
            let t = k.mul(x, y);
            r[i + j].iter_mut().zip(t).for_each(|(s, t)| *s = &*s + &t);
        }
    }
    r
}
/// Quotient and rest. The divisor starts with 1.
fn divide(k: &Field, a: &P, b: &P) -> (P, P) {
    let (mut a, mut q) = (a.clone(), vec![]);
    while a.len() >= b.len() {
        let c = a.last().unwrap().clone();
        let at = a.len() - b.len();
        for (j, y) in b.iter().enumerate() {
            let t = k.mul(&c, y);
            a[at + j].iter_mut().zip(t).for_each(|(s, t)| *s = &*s - &t);
        }
        a.pop();
        q.push(c);
    }
    q.reverse();
    (q, cut(a))
}
fn monic(k: &Field, p: &P) -> P {
    let Some(i) = p.last().and_then(|c| k.inverse(c)) else { return vec![] };
    p.iter().map(|c| k.mul(c, &i)).collect()
}
fn gcd(cx: &mut Cx, k: &Field, a: &P, b: &P) -> Result<P, Stop> {
    let (mut a, mut b) = (monic(k, a), monic(k, b));
    while !b.is_empty() {
        cx.spend((a.len() * b.len() * k.dim() * k.dim() * 20) as u64)?;
        let r = divide(k, &a, &b).1;
        (a, b) = (b, monic(k, &r));
    }
    Ok(a)
}
/// p(x + a)
fn shift(k: &Field, p: &P, a: &El) -> P {
    let mut r: P = vec![];
    for c in p.iter().rev() {
        r = times(k, &r, &vec![a.clone(), k.of(Rat::one())]);
        if r.is_empty() {
            r.push(c.clone());
        } else {
            r[0].iter_mut().zip(c).for_each(|(s, t)| *s = &*s + t);
        }
    }
    r
}
/// The factors that cannot be split further of a polynomial that starts with 1 and has no factor twice; and whether that
/// is sure.
fn split(cx: &mut Cx, k: &Field, p: &P) -> Result<(Vec<P>, bool), Stop> {
    if p.len() <= 2 {
        return Ok((vec![p.clone()], true));
    }
    let degree = (p.len() - 1) * k.dim();
    if degree > 120 {
        return cx.refuse(Kind::Budget, "The degree is too high for factors with these roots");
    }
    // For almost every shift the product of the conjugates has no factor twice.
    for s in 1..40i64 {
        let mut a = k.of(Rat::zero());
        for i in 0..k.gens.len() {
            let by = Rat::from(s * (i as i64 + 1) + (i as i64 * i as i64));
            a.iter_mut().zip(k.root(i)).for_each(|(x, r)| *x = &*x + &(&by * &r));
        }
        let back: El = a.iter().map(|x| -x.clone()).collect();
        let moved = shift(k, p, &back);
        // By its values at whole numbers and the differences between them.
        let mut v = vec![];
        for t in 0..=degree as i64 {
            cx.spend((p.len() * k.dim() + k.dim().pow(3) * 4) as u64 * 4)?;
            let at = Rat::from(t);
            let mut sum = k.of(Rat::zero());
            for c in moved.iter().rev() {
                sum.iter_mut().zip(c).for_each(|(s, c)| *s = &(&*s * &at) + c);
            }
            v.push(k.norm(&sum));
        }
        for j in 1..v.len() {
            for i in (j..v.len()).rev() {
                v[i] = &(&v[i] - &v[i - 1]) / &Rat::from(j as i64);
            }
        }
        let mut n = Poly::zero();
        for (j, c) in v.iter().enumerate().rev() {
            n = n.try_mul(&Poly::var(0).plus(Poly::constant(Rat::from(-(j as i64))))).ok_or(()).or_else(|_| cx.refuse(Kind::Budget, "These factors take too long"))?.plus(Poly::constant(c.clone()));
        }
        let (_, fs, sure) = factor_full(&n);
        cx.spend(0)?;
        if fs.iter().any(|f| f.1 > 1) {
            continue;
        }
        let (mut rest, mut out) = (p.clone(), vec![]);
        for (f, _) in fs {
            let mut h: P = vec![k.of(Rat::zero()); f.degree(0) as usize + 1];
            f.terms().for_each(|(m, c)| h[m.first().map_or(0, |n| *n as usize)][0] = c.clone());
            let g = gcd(cx, k, &rest, &shift(k, &h, &a))?;
            if g.len() > 1 {
                rest = divide(k, &rest, &g).0;
                out.push(g);
            }
        }
        if rest.len() > 1 {
            out.push(rest);
        }
        return Ok((out, sure));
    }
    cx.refuse(Kind::Budget, "These factors take too long")
}
/// All factors of a polynomial that starts with 1, and how often they occur.
fn factors(cx: &mut Cx, k: &Field, p: &P) -> Result<(Vec<(P, usize)>, bool), Stop> {
    let slope = |p: &P| cut(p.iter().enumerate().skip(1).map(|(i, c)| c.iter().map(|x| x * &Rat::from(i as i64)).collect()).collect());
    // What is left of a factor of multiplicity m after `m` rounds.
    let (mut out, mut sure, mut p, mut m) = (vec![], true, p.clone(), 0);
    let mut own = divide(k, &p, &gcd(cx, k, &p, &slope(&p))?).0;
    while p.len() > 1 {
        m += 1;
        p = divide(k, &p, &own).0;
        let more = if p.len() > 1 { gcd(cx, k, &p, &own)? } else { vec![k.of(Rat::one())] };
        let once = divide(k, &own, &more).0;
        if once.len() > 1 {
            let (fs, s) = split(cx, k, &once)?;
            sure &= s;
            out.extend(fs.into_iter().map(|f| (f, m)));
        }
        own = more;
    }
    Ok((out, sure))
}

// ---------- reading ----------
/// Roots in `e`: `value^(1/size)`. `None`: there is something else that is no rational number.
fn roots(cx: &mut Cx, e: &Expr, x: &[Expr], out: &mut Vec<(Rat, usize)>) -> Result<bool, Stop> {
    if e.as_rat().is_some() || x.contains(e) {
        return Ok(true);
    }
    if e.is(sym::I) {
        out.push((Rat::from(-1), 2));
        return Ok(true);
    }
    if e.is_number() {
        out.push((Rat::from(-1), 2));
        return Ok(cx.value(&Expr::call("Re", vec![e.clone()]))?.as_rat().is_some() && cx.value(&Expr::call("Im", vec![e.clone()]))?.as_rat().is_some());
    }
    match (e.head_sym(), e.args()) {
        (Some(sym::PLUS | sym::TIMES), v) => {
            for t in v {
                if !roots(cx, t, x, out)? {
                    return Ok(false);
                }
            }
            Ok(true)
        }
        (Some(sym::POWER), [b, n]) => match (b.as_rat(), n.as_rat()) {
            (Some(b), Some(n)) if !b.is_neg() => {
                let Some(q) = n.den().to_i64().filter(|q| *q <= 24) else { return Ok(false) };
                out.push((b, q as usize));
                Ok(true)
            }
            (_, Some(n)) if n.is_int() && !n.is_neg() => roots(cx, b, x, out),
            _ => Ok(false),
        },
        _ => Ok(false),
    }
}
/// `e` as a number of the field; `known` are roots that the field has in another form.
fn read(cx: &mut Cx, k: &Field, known: &[((Rat, usize), El)], e: &Expr) -> Result<Option<El>, Stop> {
    if let Some(r) = e.as_rat() {
        return Ok(Some(k.of(r)));
    }
    let find = |r: &Rat, q: usize| k.gens.iter().position(|g| g.0 == *r && g.1 % q == 0).map(|i| (k.root(i), k.gens[i].1 / q)).or_else(|| known.iter().find(|n| n.0.0 == *r && n.0.1 % q == 0).map(|n| (n.1.clone(), n.0.1 / q)));
    let raise = |b: &El, n: usize| (0..n).fold(k.of(Rat::one()), |a, _| k.mul(&a, b));
    if e.is_number() || e.is(sym::I) {
        let (Some(re), Some(im)) = (cx.value(&Expr::call("Re", vec![e.clone()]))?.as_rat(), cx.value(&Expr::call("Im", vec![e.clone()]))?.as_rat()) else { return Ok(None) };
        let Some((i, _)) = find(&Rat::from(-1), 2) else { return Ok(None) };
        let mut v: El = i.iter().map(|x| x * &im).collect();
        v[0] = &v[0] + &re;
        return Ok(Some(v));
    }
    let parts = |cx: &mut Cx| -> Result<Option<Vec<El>>, Stop> { e.args().iter().map(|t| read(cx, k, known, t)).collect::<Result<Option<Vec<_>>, _>>() };
    Ok(match (e.head_sym(), e.args()) {
        (Some(sym::PLUS), _) => parts(cx)?.map(|v| v.iter().fold(k.of(Rat::zero()), |a, b| a.iter().zip(b).map(|(x, y)| x + y).collect())),
        (Some(sym::TIMES), _) => parts(cx)?.map(|v| v.iter().fold(k.of(Rat::one()), |a, b| k.mul(&a, b))),
        (Some(sym::POWER), [b, n]) => match (b.as_rat(), n.as_rat()) {
            (Some(b), Some(n)) => {
                let q = n.den().to_i64().unwrap_or(0) as usize;
                let Some((r, each)) = find(&b, q) else { return Ok(None) };
                // b^(p/q) = b^(whole) times a power of the root between 0 and 1.
                let p = n.num().to_i64().unwrap_or(0);
                let v = raise(&r, each * p.rem_euclid(q as i64) as usize);
                let whole = p.div_euclid(q as i64);
                if whole.abs() > 1000 {
                    return Ok(None);
                }
                let by = if whole < 0 { b.recip() } else { b };
                let by = (0..whole.abs()).fold(Rat::one(), |a, _| &a * &by);
                Some(v.iter().map(|x| x * &by).collect())
            }
            _ => None,
        },
        _ => None,
    })
}
/// The field with all of these roots.
fn field(cx: &mut Cx, mut all: Vec<(Rat, usize)>) -> Result<(Field, Vec<((Rat, usize), El)>), Stop> {
    // Roots of the same number are powers of one of them.
    let mut gens: Vec<(Rat, usize)> = vec![];
    all.sort_by_key(|g| g.0.is_neg());
    for (r, q) in all {
        match gens.iter_mut().find(|g| g.0 == r) {
            Some(g) => g.1 = quod_num::Int::from(g.1 as i64).lcm(&quod_num::Int::from(q as i64)).to_i64().unwrap_or(1000) as usize,
            None => gens.push((r, q)),
        }
    }
    let mut k = Field { gens: vec![] };
    let mut known: Vec<((Rat, usize), El)> = vec![];
    for (r, q) in gens {
        if k.dim() * q > 24 {
            return cx.refuse(Kind::Budget, "These are too many roots for one question");
        }
        // t^q - r, over the roots that are there.
        let mut p = vec![k.of(Rat::zero()); q + 1];
        p[0] = k.of(-r.clone());
        p[q] = k.of(Rat::one());
        let (fs, _) = factors(cx, &k, &p)?;
        if fs.len() == 1 && fs[0].1 == 1 {
            let grow = |v: &El| { let mut v = v.clone(); v.resize(v.len() * q, Rat::zero()); v };
            known.iter_mut().for_each(|n| n.1 = grow(&n.1));
            k.gens.push((r, q));
            continue;
        }
        // One of the others may be this one already: which one, the decimals tell.
        let want = (!r.is_neg()).then(|| r.to_f64().powf(1.0 / q as f64));
        let same = fs.iter().filter(|f| f.0.len() == 2).map(|f| f.0[0].iter().map(|x| -x.clone()).collect::<El>()).find(|v| {
            quod_engine::numeric::real(&k.write(v)).zip(want).is_some_and(|(a, b)| (a - b).abs() < 1e-9 * (1.0 + b.abs()))
        });
        let Some(same) = same else { return cx.refuse(Kind::Unsupported, "These roots depend on each other in a way that is not known here") };
        known.push(((r, q), same));
    }
    Ok((k, known))
}
/// `Factor[p, Extension -> a]`
pub fn factor(cx: &mut Cx, a: &[Expr]) -> Result<Out, Stop> {
    let Some([o, v]) = a[1].args_if(sym::RULE) else { return cx.refuse(Kind::Input, "Factor takes an expression and an option, such as Extension -> Sqrt[2]") };
    let more = match (o.as_sym().map_or("", |s| s.name()), v) {
        ("GaussianIntegers", v) if v.is(sym::TRUE) => vec![cx.value(&Expr::fn1(sym::SQRT, Expr::from(-1)))?],
        ("GaussianIntegers", v) if v.is(sym::FALSE) => return Ok(Out::Eval(Expr::call("Factor", vec![a[0].clone()]))),
        ("Extension", v) if v.is(sym::NONE) => return Ok(Out::Eval(Expr::call("Factor", vec![a[0].clone()]))),
        ("Extension", v) if v.is_sym("Automatic") => vec![],
        ("Extension", v) => elements(v).unwrap_or_else(|| vec![v.clone()]),
        _ => return cx.refuse(Kind::Unsupported, format!("Factor knows the options Extension and GaussianIntegers, and not {}", o.text(60).0)),
    };
    let mut all = vec![];
    let golden = quod_expr::parse("(1+Sqrt[5])/2").expect("a formula of this file");
    let more = more.iter().map(|e| cx.value(&e.subst_raw(&Expr::sym("GoldenRatio"), &golden))).collect::<Result<Vec<_>, _>>()?;
    for e in &more {
        let before = all.len();
        if !roots(cx, e, &[], &mut all)? || all[before..].windows(2).any(|w| w[0] != w[1]) {
            return cx.refuse(Kind::Unsupported, format!("Extension takes roots of rational numbers, one by one in a list, and not {}", e.text(60).0));
        }
    }
    if let Some(l) = elements(&a[0]) {
        return Ok(Out::Eval(Expr::list(l.into_iter().map(|e| Expr::call("Factor", vec![e, a[1].clone()])).collect())));
    }
    let whole = cx.value(&Expr::call("Together", vec![a[0].clone()]))?;
    let mut out = vec![];
    for (part, sign) in [("Numerator", 1), ("Denominator", -1)] {
        let p = cx.value(&Expr::call(part, vec![whole.clone()]))?;
        if p.as_rat().is_some() {
            out.push(Expr::fn2(sym::POWER, p, Expr::from(sign)));
            continue;
        }
        for (f, n) in pieces(cx, &p, &all)? {
            out.push(Expr::fn2(sym::POWER, f, Expr::from(sign * n as i64)));
        }
    }
    Ok(Out::Done(cx.value(&Expr::of(sym::TIMES, out))?))
}
/// The factors of a polynomial and how often they occur, a number first.
fn pieces(cx: &mut Cx, p: &Expr, all: &[(Rat, usize)]) -> Result<Vec<(Expr, usize)>, Stop> {
    let x = p.variables();
    let mut all = all.to_vec();
    let mut whole = vec![];
    if x.is_empty() || !roots(cx, p, &x, &mut all)? {
        return cx.refuse(Kind::Unsupported, "Factors with roots are found for polynomials whose coefficients are rational numbers and roots of them");
    }
    // x^2 - 2 y^2 is x^2 - 2 with y in the place of 1.
    let mut g = Gens::default();
    let Some(q) = convert::to_poly(p, &mut g) else { return cx.refuse(Kind::Budget, "This is too large to be factored") };
    let mut terms: Vec<(Vec<usize>, Expr)> = vec![];
    for (m, c) in q.terms() {
        let of = |x: &Expr| g.all().iter().position(|t| t == x).and_then(|k| m.get(k)).map_or(0, |n| *n as usize);
        let rest = m.iter().zip(g.all()).filter(|t| *t.0 > 0 && !x.contains(t.1)).map(|(n, t)| Expr::fn2(sym::POWER, t.clone(), Expr::from(*n as i64)));
        terms.push((x.iter().map(of).collect(), cx.value(&Expr::of(sym::TIMES, std::iter::once(Expr::rat(c.clone())).chain(rest).collect()))?));
    }
    let degree = terms.iter().map(|t| t.0.iter().sum::<usize>()).max().unwrap_or(0);
    let even = x.len() == 2 && terms.iter().all(|t| t.0.iter().sum::<usize>() == degree);
    if terms.is_empty() || x.len() > 1 && !even {
        return cx.refuse(Kind::Unsupported, "Factors with roots are found for polynomials in one variable");
    }
    if degree > 60 {
        return cx.refuse(Kind::Budget, "The degree is too high for factors with these roots");
    }
    let (k, known) = field(cx, all)?;
    let mut c: P = vec![k.of(Rat::zero()); degree + 1];
    for (m, e) in terms {
        let Some(v) = read(cx, &k, &known, &e)? else { return cx.refuse(Kind::Unsupported, format!("{} is not a sum of products of the roots", e.text(60).0)) };
        c[m[0]].iter_mut().zip(v).for_each(|(s, t)| *s = &*s + &t);
    }
    let c = cut(c);
    let top = c.last().unwrap().clone();
    let c = monic(&k, &c);
    let (fs, sure) = factors(cx, &k, &c)?;
    // The factors are multiplied out again.
    let mut back: P = vec![k.of(Rat::one())];
    for (f, n) in &fs {
        for _ in 0..*n {
            back = times(&k, &back, f);
        }
    }
    if back != c {
        return cx.refuse(Kind::Unsupported, "The factors that were found do not multiply back");
    }
    if !sure {
        cx.note("Some of the factors may split further");
    }
    whole.push((k.write(&top), 1));
    let missing = if even { degree + 1 - c.len() } else { 0 };
    if missing > 0 {
        whole.push((x[1].clone(), missing));
    }
    for (f, n) in fs {
        let top = f.len() - 1;
        let term = |(j, c): (usize, &El)| {
            let mut v = vec![k.write(c), power(x[0].clone(), j, 1)];
            v.extend(even.then(|| power(x[1].clone(), top - j, 1)));
            Expr::of(sym::TIMES, v)
        };
        whole.push((Expr::of(sym::PLUS, f.iter().enumerate().map(term).collect()), n));
    }
    Ok(whole)
}
