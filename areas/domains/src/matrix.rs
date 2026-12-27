//! Matrices over a domain, and the forms of Hermite and Smith.
use crate::domain::{call, element, field_said, items, letters, need_field, open, root_of, write, Dom};
use crate::work::{done, int, inverse_of, long, residue};
use quod_area::{say, Cx, No, Out, R};
use quod_expr::Expr;
use quod_num::{Int, Rat, Rationals, Ring};
use quod_poly::{finite::Galois, linear, linear::Matrix};

type F = Vec<u64>;
fn rows(cx: &mut Cx, e: &Expr) -> R<Vec<Vec<Expr>>> {
    let v: Vec<Vec<Expr>> = items(e).iter().map(items).collect();
    let wide = v.first().map_or(0, Vec::len);
    if !e.is_list() || wide == 0 || v.iter().any(|r| r.len() != wide) { return cx.refuse(No::Input, "This is no matrix: it needs rows of the same length, {{1, 2}, {3, 4}}") }
    if v.len() > 60 || wide > 60 { return cx.refuse(No::Unsupported, "Matrices up to 60 rows and columns can be worked with here") }
    cx.spend((v.len() * wide * 100) as u64 + (v.len() * wide * v.len().max(wide)) as u64 * 20)?;
    Ok(v)
}
fn square(cx: &mut Cx, n: usize, m: usize) -> R<()> {
    if n == m { Ok(()) } else { cx.refuse(No::Input, "The matrix has to be square, with as many rows as columns") }
}
struct Over { f: Galois, root: String, m: Matrix<F> }
fn over(cx: &mut Cx, f: Galois, e: &Expr) -> R<Over> {
    let v = rows(cx, e)?;
    let root = root_of(&[e]);
    let m = v.iter().map(|r| r.iter().map(|x| element(cx, &f, x, &root)).collect::<R<_>>()).collect::<R<_>>()?;
    Ok(Over { f, root, m })
}
impl Over {
    fn give(&self, cx: &mut Cx, m: &Matrix<F>) -> R {
        let e = Expr::list(m.iter().map(|r| Expr::list(r.iter().map(|x| write(x, &self.root)).collect())).collect());
        if letters(&e).contains(&self.root) { cx.note(say!("{r} is the element that makes the field {d}", r = self.root.clone(), d = field_said(&self.f))) }
        done(e)
    }
}
fn residues(cx: &mut Cx, e: &Expr, n: &Int) -> R<Matrix<Int>> {
    rows(cx, e)?.iter().map(|r| r.iter().map(|x| residue(cx, x, n)).collect::<R<_>>()).collect()
}
fn give(m: &Matrix<Int>) -> R {
    done(matrix(m))
}
fn matrix(m: &Matrix<Int>) -> Expr {
    Expr::list(m.iter().map(|r| Expr::list(r.iter().map(|x| int(x.clone())).collect())).collect())
}
fn fractions(m: &Matrix<Int>) -> Matrix<Rat> {
    m.iter().map(|r| r.iter().map(|x| Rat::from(x.clone())).collect()).collect()
}
fn times<T: Ring>(r: &T, a: &Matrix<T::C>, b: &Matrix<T::C>) -> Matrix<T::C> {
    a.iter().map(|x| (0..b[0].len()).map(|j| x.iter().zip(b).fold(r.zero(), |s, (p, q)| r.add(&s, &r.mul(p, &q[j])))).collect()).collect()
}
fn lowered(m: Matrix<Int>, n: &Int) -> Matrix<Int> {
    m.into_iter().map(|r| r.into_iter().map(|x| x.div_floor(n).1).collect()).collect()
}
const NUMBERS: &str = "This works modulo a number and in finite fields. Over the ordinary numbers it needs no domain";

pub fn det(cx: &mut Cx, a: &[Expr]) -> R {
    match open(cx, &a[1])? {
        Dom::Field(f) => {
            let o = over(cx, f, &a[0])?;
            square(cx, o.m.len(), o.m[0].len())?;
            match linear::determinant(&o.f, &o.m) { Some(d) => done(write(&d, &o.root)), None => long(cx) }
        }
        Dom::Ring(n, _) => { let m = residues(cx, &a[0], &n)?; square(cx, m.len(), m[0].len())?; match linear::determinant(&Rationals, &fractions(&m)) { Some(d) => done(int(d.num().div_floor(&n).1)), None => long(cx) } }
        _ => cx.refuse(No::Unsupported, NUMBERS),
    }
}
pub fn inverse(cx: &mut Cx, a: &[Expr]) -> R {
    // An element has an inverse as well
    if is_element(&a[0]) { return cx.value(&call("Power", vec![a[0].clone(), Expr::from(-1)])).map(Out::Done) }
    match open(cx, &a[1])? {
        Dom::Field(f) => {
            let o = over(cx, f, &a[0])?;
            let n = o.m.len();
            square(cx, n, o.m[0].len())?;
            let wide = o.m.iter().enumerate().map(|(i, r)| r.iter().cloned().chain((0..n).map(|j| if i == j { o.f.one() } else { o.f.zero() })).collect()).collect();
            let Some((m, lead)) = linear::reduced(&o.f, &wide) else { return long(cx) };
            if lead.iter().take(n).copied().ne(0..n) { return cx.refuse(No::Undefined, say!("This matrix has no inverse over {d}: its determinant is 0 there", d = field_said(&o.f))) }
            let m: Matrix<F> = m.iter().map(|r| r[n..].to_vec()).collect();
            let one = times(&o.f, &o.m, &m);
            if (0..n).any(|i| (0..n).any(|j| one[i][j] != if i == j { o.f.one() } else { o.f.zero() })) { return cx.refuse(No::Unsupported, "The inverse did not pass its test, so it is not given") }
            o.give(cx, &m)
        }
        Dom::Ring(q, _) => {
            let m = residues(cx, &a[0], &q)?;
            let n = m.len();
            square(cx, n, m[0].len())?;
            let Some(d) = linear::determinant(&Rationals, &fractions(&m)) else { return long(cx) };
            let left = d.num().div_floor(&q).1;
            let g = left.gcd(&q);
            if !g.is_one() { return cx.refuse(No::Undefined, say!("This matrix has no inverse modulo {q}: its determinant is {d} there, and both can be divided by {g}", q = int(q), d = int(left), g = int(g))) }
            // inverse = adjugate / determinant, and the adjugate is whole
            let wide = fractions(&m).into_iter().enumerate().map(|(i, r)| r.into_iter().chain((0..n).map(|j| Rat::from((i == j) as i64))).collect()).collect();
            let Some((w, _)) = linear::reduced(&Rationals, &wide) else { return long(cx) };
            let back = inverse_of(cx, d.num(), &q)?;
            let v = lowered(w.iter().map(|r| r[n..].iter().map(|x| (&(x * &d)).num() * &back).collect()).collect(), &q);
            let one = lowered(times(&quod_num::Integers, &m, &v), &q);
            if (0..n).any(|i| (0..n).any(|j| one[i][j] != Int::from((i == j) as i64))) { return cx.refuse(No::Unsupported, "The inverse did not pass its test, so it is not given") }
            give(&v)
        }
        _ => cx.refuse(No::Unsupported, NUMBERS),
    }
}
fn is_element(e: &Expr) -> bool {
    e.args_of("InDomain").is_some()
}
pub fn rank(cx: &mut Cx, a: &[Expr]) -> R {
    let f = need_field(cx, &a[1])?;
    let o = over(cx, f, &a[0])?;
    match linear::reduced(&o.f, &o.m) { Some((_, l)) => done(Expr::from(l.len() as i64)), None => long(cx) }
}
pub fn reduce(cx: &mut Cx, a: &[Expr]) -> R {
    let f = need_field(cx, &a[1])?;
    let o = over(cx, f, &a[0])?;
    match linear::reduced(&o.f, &o.m) { Some((m, _)) => o.give(cx, &m), None => long(cx) }
}
pub fn null(cx: &mut Cx, a: &[Expr]) -> R {
    let f = need_field(cx, &a[1])?;
    let o = over(cx, f, &a[0])?;
    let Some((m, lead)) = linear::reduced(&o.f, &o.m) else { return long(cx) };
    let v: Matrix<F> = (0..o.m[0].len()).filter(|j| !lead.contains(j)).map(|j| (0..o.m[0].len()).map(|k| if k == j { o.f.one() } else { lead.iter().position(|l| *l == k).map_or(o.f.zero(), |i| o.f.neg(&m[i][j])) }).collect()).collect();
    if v.is_empty() { cx.note("Only 0 goes to 0, so nothing is needed to make up the rest") }
    o.give(cx, &v)
}
pub fn dot(cx: &mut Cx, a: &[Expr]) -> R {
    let column = |e: &Expr| if items(e).iter().any(Expr::is_list) { e.clone() } else { Expr::list(items(e).into_iter().map(|x| Expr::list(vec![x])).collect()) };
    let single = !items(&a[1]).iter().any(Expr::is_list);
    let b = column(&a[1]);
    let out = match open(cx, &a[2])? {
        Dom::Field(f) => {
            let (x, y) = (over(cx, f.clone(), &a[0])?, over(cx, f, &b)?);
            fits(cx, x.m[0].len(), y.m.len())?;
            x.give(cx, &times(&x.f, &x.m, &y.m))?
        }
        Dom::Ring(n, _) => {
            let (x, y) = (residues(cx, &a[0], &n)?, residues(cx, &b, &n)?);
            fits(cx, x[0].len(), y.len())?;
            give(&lowered(times(&quod_num::Integers, &x, &y), &n))?
        }
        _ => return cx.refuse(No::Unsupported, NUMBERS),
    };
    // A vector comes back as one
    match out { Out::Done(e) if single => done(Expr::list(items(&e).iter().filter_map(|r| r.at(0)).collect())), o => Ok(o) }
}
fn fits(cx: &mut Cx, a: usize, b: usize) -> R<()> {
    if a == b { Ok(()) } else { cx.refuse(No::Input, say!("These do not fit together: the first has {a} columns and the second {b} rows", a, b)) }
}
pub fn power(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(k) = a[1].as_i64().filter(|k| k.abs() < 1 << 40) else { return cx.refuse(No::Input, "The power is a whole number") };
    let d = &a[2];
    let v = rows(cx, &a[0])?;
    square(cx, v.len(), v[0].len())?;
    cx.spend((v.len().pow(3) * 2000) as u64)?;
    let mut base = if k < 0 { cx.value(&call("Inverse", vec![a[0].clone(), d.clone()]))? } else { a[0].clone() };
    let mut out: Option<Expr> = None;
    let mut n = k.unsigned_abs();
    let product = |cx: &mut Cx, x: &Expr, y: &Expr| cx.value(&call("Dot", vec![x.clone(), y.clone(), d.clone()]));
    while n > 0 {
        if n & 1 == 1 { out = Some(match out { Some(o) => product(cx, &o, &base)?, None => { let one = cx.value(&call("IdentityMatrix", vec![Expr::from(v.len() as i64)]))?; product(cx, &base, &one)? } }) }
        n >>= 1;
        if n > 0 { base = product(cx, &base, &base)? }
    }
    match out { Some(o) => done(o), None => cx.value(&call("IdentityMatrix", vec![Expr::from(v.len() as i64)])).map(Out::Done) }
}
pub fn solve(cx: &mut Cx, a: &[Expr]) -> R {
    match solution(cx, &a[0], &a[1], &a[2])? { Some(v) => done(Expr::list(v)), None => cx.refuse(No::Undefined, "These equations have no solution there") }
}
/// One solution of m x = b, and a note if there are more.
pub fn solution(cx: &mut Cx, m: &Expr, b: &Expr, d: &Expr) -> R<Option<Vec<Expr>>> {
    let right = items(b);
    if rows(cx, m)?.len() != right.len() || right.iter().any(Expr::is_list) { return cx.refuse(No::Input, "The right side needs one number for each row of the matrix") }
    match open(cx, d)? {
        Dom::Field(f) => {
            let wide = Expr::list(items(m).iter().zip(&right).map(|(r, b)| Expr::list(items(r).into_iter().chain([b.clone()]).collect())).collect());
            let o = over(cx, f, &wide)?;
            let n = o.m[0].len() - 1;
            let Some((m, lead)) = linear::reduced(&o.f, &o.m) else { return long(cx) };
            if lead.contains(&n) { return Ok(None) }
            if lead.len() < n { cx.note(say!("There are {k} solutions, and this is one of them. NullSpace gives what can be added", k = int(o.f.size().pow((n - lead.len()) as u64)))) }
            Ok(Some((0..n).map(|k| write(&lead.iter().position(|l| *l == k).map_or(o.f.zero(), |i| m[i][n].clone()), &o.root)).collect()))
        }
        Dom::Ring(q, _) => {
            let a = residues(cx, m, &q)?;
            let b: Vec<Int> = right.iter().map(|x| residue(cx, x, &q)).collect::<R<_>>()?;
            // u a v = s, so s y = u b with x = v y: every line by itself
            let Some((u, s, v)) = linear::smith(&a) else { return long(cx) };
            let z = quod_num::Integers;
            let ub = times(&z, &u, &b.iter().map(|x| vec![x.clone()]).collect());
            let (mut y, mut count) = (vec![], Int::ONE);
            for (k, row) in ub.iter().enumerate() {
                let (c, t) = (row[0].div_floor(&q).1, s[k].get(k).cloned().unwrap_or(Int::ZERO));
                let g = t.gcd(&q);
                if !c.divrem(&g).1.is_zero() { return Ok(None) }
                if k >= a[0].len() { continue }
                count = &count * &g;
                let small = q.divrem(&g).0;
                y.push(vec![if small.is_one() { Int::ZERO } else { (&c.divrem(&g).0 * &inverse_of(cx, &t.divrem(&g).0, &small)?).div_floor(&small).1 }]);
            }
            for _ in y.len()..a[0].len() { y.push(vec![Int::ZERO]); count = &count * &q }
            let x = lowered(times(&z, &v, &y), &q);
            let back = lowered(times(&z, &a, &x), &q);
            if back.iter().zip(&b).any(|(p, q)| p[0] != *q) { return cx.refuse(No::Unsupported, "The solution did not pass its test, so it is not given") }
            if !count.is_one() { cx.note(say!("There are {k} solutions, and this is one of them", k = int(count))) }
            Ok(Some(x.into_iter().map(|r| int(r[0].clone())).collect()))
        }
        _ => cx.refuse(No::Unsupported, NUMBERS),
    }
}

// ---------- over the whole numbers ----------
fn whole(cx: &mut Cx, e: &Expr) -> R<Matrix<Int>> {
    let v = rows(cx, e)?;
    match v.iter().map(|r| r.iter().map(|x| x.as_int().cloned()).collect()).collect() { Some(m) => Ok(m), None => cx.refuse(No::Input, "This form is for matrices of whole numbers") }
}
fn unimodular(m: &Matrix<Int>) -> bool {
    linear::determinant(&Rationals, &fractions(m)).is_some_and(|d| d.abs().is_one())
}
const FAILED: &str = "Multiplied out again the form does not give the matrix, so it is not given";
/// {u, r} with u . m = r
pub fn hermite(cx: &mut Cx, a: &[Expr]) -> R {
    let m = whole(cx, &a[0])?;
    let Some((u, h)) = linear::hermite(&m) else { return long(cx) };
    if times(&quod_num::Integers, &u, &m) != h || !unimodular(&u) { return cx.refuse(No::Unsupported, FAILED) }
    cx.note("The first matrix times yours is the second. The first has the determinant 1 or -1, so nothing is lost");
    done(Expr::list(vec![matrix(&u), matrix(&h)]))
}
fn smith_of(cx: &mut Cx, e: &Expr) -> R<[Matrix<Int>; 3]> {
    let m = whole(cx, e)?;
    let Some((u, s, v)) = linear::smith(&m) else { return long(cx) };
    let z = &quod_num::Integers;
    if times(z, &times(z, &u, &m), &v) != s || !unimodular(&u) || !unimodular(&v) { return cx.refuse(No::Unsupported, FAILED) }
    Ok([u, s, v])
}
/// {u, s, v} with u . m . v = s
pub fn smith(cx: &mut Cx, a: &[Expr]) -> R {
    let [u, s, v] = smith_of(cx, &a[0])?;
    cx.note("The first matrix times yours times the third is the second. The first and the third have the determinant 1 or -1");
    done(Expr::list(vec![matrix(&u), matrix(&s), matrix(&v)]))
}
pub fn smith_form(cx: &mut Cx, a: &[Expr]) -> R {
    let [_, s, _] = smith_of(cx, &a[0])?;
    cx.note("Each number on the diagonal divides the next");
    give(&s)
}
pub fn hermite_form(cx: &mut Cx, a: &[Expr]) -> R {
    let m = whole(cx, &a[0])?;
    let Some((u, h)) = linear::hermite(&m) else { return long(cx) };
    if times(&quod_num::Integers, &u, &m) != h || !unimodular(&u) { return cx.refuse(No::Unsupported, FAILED) }
    cx.note("The rows were changed, from the top to the bottom a staircase");
    give(&h)
}
