//! Questions asked of the normal form.
use crate::norm::{attempt, con, int, Frac, Norm, Stop, Val, R};
use quod_expr::{Expr, Node};
use quod_num::{Ball, Rat};
use std::cmp::Ordering;

/// Deep or huge expressions are refused before any recursion touches them.
pub(crate) fn small(e: &Expr) -> bool {
    let mut stack = vec![(e, 0)];
    let mut n = 0;
    while let Some((e, depth)) = stack.pop() {
        n += 1;
        if n > 100_000 || depth > 200 {
            return false;
        }
        if let Node::Fn(h, a) = e.node() {
            stack.push((h, depth + 1));
            stack.extend(a.iter().map(|x| (x, depth + 1)));
        }
    }
    true
}
pub(crate) fn known_real(e: &Expr) -> bool {
    small(e) && attempt(|n| { let u = n.norm(e)?; Ok(n.real(&u)) }).is_ok_and(|r| r.0)
}
/// Is a - b identically zero? Returns the conditions this rests on.
pub(crate) fn equal(a: &Expr, b: &Expr) -> Result<Vec<Expr>, Stop> {
    let (yes, n) = attempt(|n| {
        let (u, v) = (n.norm(a)?, n.norm(b)?);
        n.same(&u, &v)
    })?;
    if yes || cancels(&Expr::call("Subtract", vec![a.clone(), b.clone()])) || same_power(a, b) { Ok(n.given) } else { Err(Stop::Unknown) }
}
/// Is this number 0 because logarithms or angles in it cancel? A real number between -1 and 1 is 0 if its sine is 0, or if
/// e to its power is 1, and there a sum of logarithms or angles becomes a product.
fn cancels(d: &Expr) -> bool {
    // e to the power of a large term has too many digits, and cancels with nothing in sums like these.
    let mut todo = vec![d];
    while let Some(t) = todo.pop() {
        match t.head_name() {
            Some("Plus" | "Subtract" | "Minus") => todo.extend(t.args()),
            _ if t.is_number() || number(t, 64).is_some_and(|v| v.im.is_none() && [&v.re, &v.re.neg()].iter().all(|r| r.sub(&Ball::from_i64(64, 64)).sign() == Some(-1))) => {}
            _ => return false,
        }
    }
    let small = attempt(|n| {
        let u = n.norm(d)?;
        let v = n.value(&u, 200);
        Ok(v.is_some_and(|v| v.im.is_none() && !v.nonzero() && v.re.sub(&Ball::from_i64(1, 200)).sign() == Some(-1) && v.re.add(&Ball::from_i64(1, 200)).sign() == Some(1)))
    });
    small.is_ok_and(|r| r.0) && [(Expr::call("Power", vec![Expr::sym("E"), d.clone()]), 1), (Expr::call("Sin", vec![d.clone()]), 0)].into_iter().any(|(e, k)| {
        attempt(|n| {
            let u = n.norm(&e)?;
            n.same(&u, &int(k))
        }).is_ok_and(|r| r.0)
    })
}
fn number(e: &Expr, bits: usize) -> Option<Val> {
    attempt(|n| {
        let u = n.norm(e)?;
        Ok(n.value(&u, bits))
    }).ok()?.0
}
/// Are these positive numbers whose logarithms are equal, as 3^t and 2 2^t are for t = Log[2]/Log[3/2]?
fn same_power(a: &Expr, b: &Expr) -> bool {
    fn factors(e: &Expr) -> Vec<Expr> {
        e.args_of("Times").map_or(vec![e.clone()], |v| v.iter().flat_map(factors).collect())
    }
    let minus = |e: &Expr| Expr::call("Times", [vec![Expr::from(-1)], factors(e)].concat());
    let pair = match (a.args_of("Plus"), a.args_of("Subtract")) {
        (Some([p, q]), _) if b.is_int(0) => (p.clone(), minus(q)),
        (_, Some([p, q])) if b.is_int(0) => (p.clone(), q.clone()),
        _ => (a.clone(), b.clone()),
    };
    // -p = -q as well as p = q
    [pair.clone(), (minus(&pair.0), minus(&pair.1))].iter().any(|(p, q)| {
        let Some((p, q)) = logarithm(p).zip(logarithm(q)) else { return false };
        attempt(|n| {
            let (u, v) = (n.norm(&p)?, n.norm(&q)?);
            n.same(&u, &v)
        }).is_ok_and(|r| r.0)
    })
}
/// The logarithm of a positive number, taken apart: of b^k for a positive b and a real k it is k times that of b.
fn logarithm(e: &Expr) -> Option<Expr> {
    let positive = |e: &Expr| number(e, 200).is_some_and(|v| v.im.is_none() && v.re.sign() == Some(1));
    match (e.head_name(), e.args()) {
        (Some("Power"), [b, k]) if positive(b) && number(k, 200).is_some_and(|v| v.im.is_none()) => Some(Expr::call("Times", vec![k.clone(), logarithm(b)?])),
        (Some("Times"), v) => {
            // The signs of the numbers in front may cancel.
            let (numbers, rest): (Vec<Expr>, Vec<Expr>) = v.iter().cloned().partition(Expr::is_number);
            let front = (!numbers.is_empty()).then(|| Expr::call("Times", numbers));
            let ln = |t: &Expr| Expr::call("Log", vec![t.clone()]);
            let front = front.map_or(Some(vec![]), |c| positive(&c).then(|| vec![ln(&c)]))?;
            let rest: Vec<Expr> = rest.iter().map(logarithm).collect::<Option<_>>()?;
            Some(Expr::call("Plus", [front, rest].concat()))
        }
        _ => positive(e).then(|| Expr::call("Log", vec![e.clone()])),
    }
}
/// Has `e` a value nowhere, as in 1/0?
pub(crate) fn undefined(e: &Expr) -> bool {
    matches!(attempt(|n| n.norm(e)), Err(Stop::Undefined | Stop::Hidden))
}
pub(crate) enum Zero {
    Always,
    Never,
    Unsure,
}
/// Where can `e` vanish?
pub(crate) fn vanishing(e: &Expr) -> (Zero, Vec<Expr>) {
    match attempt(|n| {
        let u = n.norm(e)?;
        Ok(if n.is_zero(&u)? { Zero::Always } else if n.never_zero(&u) { Zero::Never } else { Zero::Unsure })
    }) {
        Ok((z, n)) => (z, n.given),
        Err(_) => (Zero::Unsure, vec![]),
    }
}
/// How a and b compare at every real point where both are defined.
pub(crate) fn compare(a: &Expr, b: &Expr) -> Option<(Ordering, Vec<Expr>)> {
    let (o, n) = attempt(|n| {
        let (u, v) = (n.norm(a)?, n.norm(b)?);
        let d = n.sub(&u, &v)?;
        if n.is_zero(&d)? {
            return Ok(Some(Ordering::Equal));
        }
        // I < Pi + I is meaningless although the difference is real
        if !n.real(&u) || !n.real(&v) {
            return Ok(None);
        }
        for p in [300, 2000] {
            if let Some(v) = n.value(&d, p) {
                match (v.im, v.re.sign()) {
                    (Some(_), _) => return Ok(None),
                    (None, Some(s)) if s != 0 => return Ok(Some(s.cmp(&0))),
                    _ => {}
                }
            }
        }
        if cancels(&Expr::call("Subtract", vec![a.clone(), b.clone()])) {
            return Ok(Some(Ordering::Equal));
        }
        let m = n.neg(&d);
        Ok(match (n.sign(&d), n.sign(&m)) {
            (2, _) => Some(Ordering::Greater),
            (_, 2) => Some(Ordering::Less),
            _ => None,
        })
    })
    .ok()?;
    Some((o?, n.given))
}
/// Is the constant `e` real and within `err` of `v`?
pub(crate) fn within(e: &Expr, v: &Rat, err: &Rat) -> bool {
    let bits = 80 + (err.den().bits() + v.num().bits()).saturating_sub(v.den().bits());
    if bits > 400_000 {
        return false;
    }
    [bits, 2 * bits + 200].into_iter().any(|p| {
        attempt(|n| {
            let u = n.norm(e)?;
            let Some(b) = n.value(&u, p).filter(|b| b.im.is_none()) else { return Ok(false) };
            let unit = Rat::from(2).pow(p as i64);
            let at = |x| Rat::from(x) / unit.clone();
            Ok(at(b.re.lo()) >= v - err && at(b.re.hi()) <= v + err)
        })
        .is_ok_and(|r| r.0)
    })
}
/// f(lo) + ... + f(hi) = s, adding every term.
pub(crate) fn adds_up(f: &Expr, k: &Expr, lo: i64, hi: i64, s: &Expr) -> Result<Vec<Expr>, Stop> {
    let (yes, n) = attempt(|n| {
        let mut t = int(0);
        for j in lo..=hi {
            let v = n.norm(&f.subst_raw(k, &Expr::from(j)))?;
            t = n.add(&t, &v)?;
        }
        let s = n.norm(s)?;
        n.same(&t, &s)
    })?;
    if yes { Ok(n.given) } else { Err(Stop::Unknown) }
}

type Mat = Vec<Vec<Frac>>;
fn entries(n: &mut Norm, m: &[Vec<Expr>]) -> R<Mat> {
    m.iter().map(|r| r.iter().map(|e| n.norm(e)).collect()).collect()
}
/// Rows and columns of a matrix whose rows all have the same length.
pub(crate) fn shape(m: &[Vec<Expr>]) -> Option<(usize, usize)> {
    let c = m.first()?.len();
    (c > 0 && m.iter().all(|r| r.len() == c && r.iter().all(small))).then_some((m.len(), c))
}
/// a . b = c, multiplied out. `c = None` stands for the identity matrix.
pub(crate) fn product(a: &[Vec<Expr>], b: &[Vec<Expr>], c: Option<&[Vec<Expr>]>) -> Option<Vec<Expr>> {
    let ((r, m), (m2, w)) = (shape(a)?, shape(b)?);
    if m != m2 || r * m * w > 200_000 || c.map_or(r != w, |c| shape(c) != Some((r, w))) {
        return None;
    }
    let (yes, n) = attempt(|n| {
        let (a, b) = (entries(n, a)?, entries(n, b)?);
        let c = match c {
            Some(c) => entries(n, c)?,
            None => (0..r).map(|i| (0..w).map(|j| int((i == j) as i64)).collect()).collect(),
        };
        for i in 0..r {
            for j in 0..w {
                let mut s = int(0);
                for k in 0..m {
                    s = n.add(&s, &n.mul(&a[i][k], &b[k][j])?)?;
                }
                if !n.same(&s, &c[i][j])? {
                    return Ok(false);
                }
            }
        }
        Ok(true)
    })
    .ok()?;
    yes.then_some(n.given)
}
/// Elimination over the rationals.
fn eliminate(mut m: Vec<Vec<Rat>>) -> Rat {
    let n = m.len();
    let mut det = Rat::one();
    for c in 0..n {
        let Some(p) = (c..n).find(|&r| !m[r][c].is_zero()) else { return Rat::zero() };
        if p != c {
            m.swap(p, c);
            det = -det;
        }
        det = &det * &m[c][c];
        for r in c + 1..n {
            let q = &m[r][c] / &m[c][c];
            if !q.is_zero() {
                for j in c..n {
                    m[r][j] = &m[r][j] - &(&q * &m[c][j]);
                }
            }
        }
    }
    det
}
/// Expansion along the rows, remembering the minor for each set of columns: no division, so
/// it needs no case distinction when an entry might vanish.
fn minors(n: &Norm, m: &Mat) -> R<Frac> {
    let w = m.len();
    let mut det: Vec<Frac> = vec![int(1)];
    for cols in 1usize..1 << w {
        let row = cols.count_ones() as usize - 1;
        let mut s = int(0);
        let mut later = row; // chosen columns to the right of j
        for j in (0..w).filter(|j| cols >> j & 1 == 1) {
            let t = n.mul(&m[row][j], &det[cols & !(1 << j)])?;
            s = if later % 2 == 0 { n.add(&s, &t)? } else { n.sub(&s, &t)? };
            later -= later.min(1);
        }
        det.push(s);
    }
    Ok(det.pop().unwrap())
}
/// det(m - x) for `x = Some(..)`, or det(m), compared with `want(norm)`.
pub(crate) fn det_is(m: &[Vec<Expr>], x: Option<&Expr>, want: &[Expr]) -> Option<Vec<Expr>> {
    let (r, w) = shape(m)?;
    if r != w || !want.iter().all(small) {
        return None;
    }
    let (yes, n) = attempt(|n| {
        let mut a = entries(n, m)?;
        let mut v = int(1);
        let x = x.map(|x| n.norm(x)).transpose()?;
        for e in want {
            // The determinant itself, or a product over the eigenvalues
            let t = n.norm(e)?;
            let t = match &x {
                Some(x) => n.sub(&t, x)?,
                None => t,
            };
            v = n.mul(&v, &t)?;
        }
        if let Some(x) = &x {
            for (i, row) in a.iter_mut().enumerate() {
                row[i] = n.sub(&row[i], x)?;
            }
        }
        let q: Option<Vec<Vec<Rat>>> = a.iter().map(|r| r.iter().map(|u| u.constant()).collect()).collect();
        let d = match q {
            Some(q) if r <= 60 => con(eliminate(q)),
            _ if r <= 9 => minors(n, &a)?,
            _ => return Err(Stop::Unknown),
        };
        n.same(&d, &v)
    })
    .ok()?;
    yes.then_some(n.given)
}
/// Is `e` built from `x` by sums, products and whole powers only, so that it has a value for
/// every x? Coefficients may be anything free of x.
pub(crate) fn polynomial(e: &Expr, x: &Expr) -> bool {
    if e == x || !e.contains(x) {
        return true;
    }
    match (e.head_name(), e.args()) {
        (Some("Plus" | "Times" | "Minus" | "Subtract"), a) => a.iter().all(|t| polynomial(t, x)),
        (Some("Divide"), [a, b]) => polynomial(a, x) && !b.contains(x),
        (Some("Power"), [b, n]) => polynomial(b, x) && n.as_i64().is_some_and(|n| n >= 0),
        _ => false,
    }
}
