//! Matrices with exact entries: rows made simple over a field, the forms of Hermite and Smith over the whole numbers, and
//! determinants, reduced rows and characteristic polynomials of whole matrices from their images modulo primes.
use crate::modp::{big_prime, Fp};
use crate::whole;
use quod_num::{work, Int, Ring};

pub type Matrix<C> = Vec<Vec<C>>;

/// The reduced rows over a field and the columns of their leading ones, `None` if the budget ran out.
pub fn reduced<R: Ring>(r: &R, m: &Matrix<R::C>) -> Option<(Matrix<R::C>, Vec<usize>)> {
    let (mut m, mut lead) = (m.clone(), vec![]);
    for c in 0..m.first().map_or(0, Vec::len) {
        let Some(k) = (lead.len()..m.len()).find(|k| !r.is_zero(&m[*k][c])) else { continue };
        let top = lead.len();
        m.swap(top, k);
        let by = m[top][c].clone();
        m[top] = m[top].iter().map(|x| r.div(x, &by)).collect::<Option<_>>()?;
        for k in (0..m.len()).filter(|k| *k != top) {
            let t = m[k][c].clone();
            if !r.is_zero(&t) {
                m[k] = m[k].iter().zip(&m[top]).map(|(x, y)| r.sub(x, &r.mul(&t, y))).collect();
            }
        }
        lead.push(c);
        work::spend((m.len() * m[0].len()) as u64).then_some(())?;
    }
    (!work::stopped()).then_some((m, lead))
}
/// The determinant over a field.
pub fn determinant<R: Ring>(r: &R, m: &Matrix<R::C>) -> Option<R::C> {
    let (mut m, mut out) = (m.clone(), r.one());
    for c in 0..m.len() {
        let Some(k) = (c..m.len()).find(|k| !r.is_zero(&m[*k][c])) else { return Some(r.zero()) };
        if k != c {
            m.swap(c, k);
            out = r.neg(&out);
        }
        out = r.mul(&out, &m[c][c]);
        for k in c + 1..m.len() {
            let t = r.div(&m[k][c], &m[c][c])?;
            m[k] = m[k].iter().zip(&m[c]).map(|(x, y)| r.sub(x, &r.mul(&t, y))).collect();
        }
        work::spend((m.len() * m.len()) as u64).then_some(())?;
    }
    (!work::stopped()).then_some(out)
}
fn unit(n: usize) -> Matrix<Int> {
    (0..n).map(|i| (0..n).map(|j| Int::from((i == j) as i64)).collect()).collect()
}
/// row i := row i - q row j, in every one of these matrices
fn take(ms: [&mut Matrix<Int>; 2], i: usize, j: usize, q: &Int) -> Option<()> {
    for m in ms {
        let from = m[j].clone();
        let bits = from.iter().map(Int::bits).max().unwrap_or(0) as u64;
        work::spend(from.len() as u64 * (4 + Int::mul_cost(bits / 64 + 1, q.bits() as u64 / 64 + 1))).then_some(())?;
        for (x, y) in m[i].iter_mut().zip(&from) {
            *x = &*x - &(q * y);
        }
    }
    Some(())
}
fn negate(ms: [&mut Matrix<Int>; 2], i: usize) {
    ms.into_iter().for_each(|m| m[i].iter_mut().for_each(|x| *x = -&*x));
}
/// (u, h) with u a = h: u has the determinant 1 or -1, h is a staircase with leading entries above 0 and, above each of
/// them, numbers from 0 on that are smaller than it.
pub fn hermite(a: &Matrix<Int>) -> Option<(Matrix<Int>, Matrix<Int>)> {
    let (mut h, mut u, mut top) = (a.clone(), unit(a.len()), 0);
    for c in 0..a.first().map_or(0, Vec::len) {
        // Euclid's algorithm on the column: the smallest entry takes the others down
        loop {
            let Some(k) = (top..h.len()).filter(|k| !h[*k][c].is_zero()).min_by_key(|k| h[*k][c].abs()) else { break };
            h.swap(top, k);
            u.swap(top, k);
            for k in top + 1..h.len() {
                let q = h[k][c].div_floor(&h[top][c]).0;
                if !q.is_zero() {
                    take([&mut h, &mut u], k, top, &q)?;
                }
            }
            if h[top + 1..].iter().all(|r| r[c].is_zero()) {
                break;
            }
        }
        if h.get(top).is_none_or(|r| r[c].is_zero()) {
            continue;
        }
        if h[top][c].is_neg() {
            negate([&mut h, &mut u], top);
        }
        for k in 0..top {
            let q = h[k][c].div_floor(&h[top][c]).0;
            take([&mut h, &mut u], k, top, &q)?;
        }
        top += 1;
    }
    Some((u, h))
}
fn turned(m: &Matrix<Int>) -> Matrix<Int> {
    (0..m.first().map_or(0, Vec::len)).map(|j| m.iter().map(|r| r[j].clone()).collect()).collect()
}
/// (u, d, v) with u a v = d: u and v have the determinant 1 or -1, and d has numbers from 0 on along its diagonal, each of
/// which divides the next.
pub fn smith(a: &Matrix<Int>) -> Option<(Matrix<Int>, Matrix<Int>, Matrix<Int>)> {
    let (rows, columns) = (a.len(), a.first().map_or(0, Vec::len));
    let (mut d, mut u, mut v) = (a.clone(), unit(rows), unit(columns));
    for t in 0..rows.min(columns) {
        loop {
            let least = (t..rows).flat_map(|i| (t..columns).map(move |j| (i, j))).filter(|(i, j)| !d[*i][*j].is_zero()).min_by_key(|(i, j)| d[*i][*j].abs());
            let Some((i, j)) = least else { return Some((u, d, v)) };
            d.swap(t, i);
            u.swap(t, i);
            d.iter_mut().chain(v.iter_mut()).for_each(|r| r.swap(t, j));
            for i in t + 1..rows {
                let q = d[i][t].div_floor(&d[t][t]).0;
                if !q.is_zero() {
                    take([&mut d, &mut u], i, t, &q)?;
                }
            }
            let (mut e, mut w) = (turned(&d), turned(&v));
            for j in t + 1..columns {
                let q = e[j][t].div_floor(&e[t][t]).0;
                if !q.is_zero() {
                    take([&mut e, &mut w], j, t, &q)?;
                }
            }
            (d, v) = (turned(&e), turned(&w));
            if (t + 1..rows).any(|i| !d[i][t].is_zero()) || (t + 1..columns).any(|j| !d[t][j].is_zero()) {
                continue;
            }
            // One that it does not divide comes into its row, and a smaller one is found
            let Some(i) = (t + 1..rows).find(|i| d[*i].iter().any(|x| !x.divrem(&d[t][t]).1.is_zero())) else { break };
            take([&mut d, &mut u], t, i, &-&Int::ONE)?;
        }
        if d[t][t].is_neg() {
            negate([&mut d, &mut u], t);
        }
    }
    Some((u, d, v))
}

// ---------- whole matrices modulo primes ----------
//
// Every number asked for is a determinant of parts of the matrix. The product of the lengths of its rows is a bound for it
// (Hadamard 1893), so its remainders modulo primes whose product is more than twice the bound say what it is: nothing is
// guessed, and no number on the way is longer than the result.
type Image = Vec<Vec<u64>>;
fn image(f: &Fp, m: &Matrix<Int>) -> Image {
    m.iter().map(|r| r.iter().map(|x| f.int(x)).collect()).collect()
}
/// Adds up over the rows how long a row is, in bits, rounded up. A row of zeros counts nothing.
fn row_bits<'a>(rows: impl Iterator<Item = &'a Vec<Int>>) -> usize {
    rows.map(|r| r.iter().fold(Int::ZERO, |s, x| s + x * x).bits().div_ceil(2)).sum()
}
/// What the images of the entries modulo one prime cost.
fn image_cost(m: &Matrix<Int>) -> u64 {
    m.iter().flatten().map(|x| x.bits() as u64 / 16 + 4).sum()
}
enum Step {
    Use(Vec<u64>),
    /// This prime is of no use.
    Skip,
    /// No prime will be: what was asked for is wrong.
    Stop,
}
/// The numbers whose residues `one` makes modulo primes, until the product of these has more than `bits` bits. The outer
/// `None`: the budget is gone; the inner one: `one` says to stop. Where `check` can say that numbers are right, fewer primes
/// are taken if the numbers are small.
fn together(bits: usize, each: u64, mut one: impl FnMut(&Fp) -> Step, check: Option<&dyn Fn(&[Int]) -> Option<bool>>) -> Option<Option<Vec<Int>>> {
    let (mut fs, mut all): (Vec<Fp>, Vec<Vec<u64>>) = (vec![], vec![]);
    let mut product = Int::ONE;
    let (mut i, mut look) = (0, 4);
    while product.bits() <= bits + 1 {
        // The last prime has seen the numbers that the others make: a look at a few of them, then at all, then the proof
        if let Some(check) = check.filter(|_| fs.len() == look && fs.len() * 45 < bits) {
            let (last, n) = (fs.len() - 1, all[0].len());
            let agree = |v: &[Int]| v.iter().zip(&all[last]).all(|(x, r)| fs[last].int(x) == *r);
            look += look / 2;
            if agree(&joined(&fs[..last], &all, n.min(3))?) {
                let v = joined(&fs[..last], &all, n)?;
                if agree(&v) && check(&v)? {
                    return Some(Some(v));
                }
            }
        }
        work::spend(each).then_some(())?;
        let f = big_prime(i);
        i += 1;
        match one(&f) {
            Step::Use(r) => all.push(r),
            Step::Skip => continue,
            Step::Stop => return Some(None),
        }
        product = &product * &Int::from(f.p);
        fs.push(f);
    }
    let count = all.first().map_or(0, Vec::len);
    joined(&fs, &all, count).map(Some)
}
/// The first `count` numbers from their residues modulo each of the primes, by digits in the mixed radix of these (Garner
/// 1959).
fn joined(fs: &[Fp], all: &[Vec<u64>], count: usize) -> Option<Vec<Int>> {
    let n = fs.len();
    work::spend((n * n) as u64 * (count as u64 + 8)).then_some(())?;
    let radices: Vec<u64> = fs.iter().map(|f| f.p).collect();
    // parts[i][j] is the product of the first j primes modulo the i-th, and the last one is the inverse of the product of
    // all before.
    let parts: Vec<Vec<u64>> = fs.iter().enumerate().map(|(i, f)| {
        let mut r = vec![1];
        r.extend(radices[..i].iter().scan(1, |a, p| { *a = f.mul(*a, f.red(*p)); Some(*a) }));
        r[i] = f.inv(r[i]);
        r
    }).collect();
    let product = radices.iter().fold(Int::ONE, |a, p| &a * &Int::from(*p));
    let half = product.shr(1);
    let mut digits = vec![0; n];
    Some((0..count).map(|k| {
        for (i, f) in fs.iter().enumerate() {
            let big = f.p * f.p * 2;
            let before = digits[..i].iter().zip(&parts[i]).fold(0, |s, (d, p)| { let s: u64 = s + d * p; if s >= big { s - big } else { s } });
            digits[i] = f.mul(f.sub(all[i][k], f.red(before)), parts[i][i]);
        }
        let x = Int::of_mixed_radix(&digits, &radices);
        if x > half { &x - &product } else { x }
    }).collect())
}
/// The determinant of a square matrix of whole numbers. `None`: the budget is gone.
pub fn determinant_whole(m: &Matrix<Int>) -> Option<Int> {
    let n = m.len();
    if n == 0 {
        return Some(Int::ONE);
    }
    let bits = row_bits(m.iter()).min(row_bits(turned(m).iter()));
    let v = together(bits, image_cost(m) + (n * n * n) as u64 / 3, |f| {
        let mut a = image(f, m);
        let mut d = 1;
        for c in 0..n {
            let Some(k) = (c..n).find(|k| { let x = &mut a[*k][c]; *x = f.red(*x); *x != 0 }) else { return Step::Use(vec![0]) };
            if k != c {
                a.swap(k, c);
                d = f.sub(0, d);
            }
            let (above, below) = a.split_at_mut(c + 1);
            let top = &mut above[c];
            top[c..].iter_mut().for_each(|x| *x = f.red(*x));
            d = f.mul(d, top[c]);
            let by = f.inv(top[c]);
            for r in below {
                let t = f.mul(f.red(r[c]), by);
                if t != 0 {
                    f.add_to(&mut r[c + 1..], &top[c + 1..], f.p - t);
                }
            }
        }
        Step::Use(vec![d])
    }, None)??;
    v.into_iter().next()
}
/// The reduced rows of a matrix of whole numbers over the fractions: rows times a common denominator above 0.
#[derive(Clone, Debug, PartialEq)]
pub struct Reduced {
    /// The rows that are not zero. Divided by `over` they have a leading one, alone in its column.
    pub rows: Matrix<Int>,
    pub over: Int,
    /// The columns of the leading ones, as many as the rank.
    pub leads: Vec<usize>,
}
/// The rows modulo one prime.
struct Shape {
    rows: Image,
    leads: Vec<usize>,
    /// Where the rows with the leading ones came from.
    from: Vec<usize>,
    det: u64,
}
/// The reduced rows modulo a prime, with leading ones only from the first `most` rows.
fn shape(f: &Fp, mut a: Image, most: usize, wide: usize) -> Shape {
    let (mut leads, mut from, mut det) = (vec![], (0..a.len()).collect::<Vec<_>>(), 1);
    for c in 0..wide {
        let top = leads.len();
        if top == most {
            break;
        }
        for r in &mut a {
            r[c] = f.red(r[c]);
        }
        let Some(k) = (top..most).find(|k| a[*k][c] != 0) else { continue };
        if k != top {
            a.swap(k, top);
            from.swap(k, top);
            det = f.sub(0, det);
        }
        det = f.mul(det, a[top][c]);
        let mut row = std::mem::take(&mut a[top]);
        let by = f.inv(row[c]);
        row[c..].iter_mut().for_each(|x| *x = f.mul(f.red(*x), by));
        for (_, r) in a.iter_mut().enumerate().filter(|x| x.0 != top) {
            let t = r[c];
            if t != 0 {
                f.add_to(&mut r[c..], &row[c..], f.p - t);
            }
        }
        a[top] = row;
        leads.push(c);
    }
    a.iter_mut().flatten().for_each(|x| *x = f.red(*x));
    from.truncate(leads.len());
    Shape { rows: a, leads, from, det }
}
/// The reduced rows of a matrix of whole numbers. `None`: the budget is gone.
///
/// The leading columns and as many independent rows are taken from the first prime. If they are wrong, a later prime says
/// so; if all primes agree, every residue below is right for each of them, and their product leaves no other choice.
pub fn reduced_whole(m: &Matrix<Int>) -> Option<Reduced> {
    let m = &m.iter().map(|r| whole::primitive(r)).collect::<Option<Matrix<Int>>>()?;
    let wide = m.first().map_or(0, Vec::len);
    let each = image_cost(m) + (m.len() * m.len().min(wide) * wide) as u64;
    let mut first = 0;
    loop {
        work::spend(each).then_some(())?;
        let f = big_prime(first);
        let guess = shape(&f, image(&f, m), m.len(), wide);
        let rank = guess.leads.len();
        if rank == 0 && m.iter().flatten().all(Int::is_zero) {
            return Some(Reduced { rows: vec![], over: Int::ONE, leads: vec![] });
        }
        // The rows with the leading ones first
        let mut order = guess.from.clone();
        order.extend((0..m.len()).filter(|i| !guess.from.contains(i)));
        let sorted: Matrix<Int> = order.iter().map(|i| m[*i].clone()).collect();
        // The rows left over are sums of the others: an entry times the denominator, less rank products of an entry and
        // a determinant.
        let widest = sorted[rank..].iter().flatten().map(Int::bits).max().unwrap_or(0);
        let bits = row_bits(sorted[..rank].iter()) + widest + if rank < m.len() { usize::BITS as usize - rank.leading_zeros() as usize + 1 } else { 0 };
        let rest: Vec<usize> = (0..wide).filter(|c| !guess.leads.contains(c)).collect();
        // The columns with leading ones times these rows are the other columns times the denominator. With that, and as many
        // independent rows, the rows are right however small the product of the primes is.
        let check = |v: &[Int]| {
            let (over, rows) = v.split_first()?;
            let words = |v: &[Int]| whole::bits(v) as u64 / 64 + 1;
            let widest = sorted.iter().map(|r| words(r)).max()?;
            for r in &sorted {
                work::spend((rank * rest.len()) as u64 * (4 + Int::mul_cost(words(v), widest))).then_some(())?;
                for (j, c) in rest.iter().enumerate() {
                    let sum = guess.leads.iter().enumerate().fold(Int::ZERO, |s, (i, l)| &s + &(&r[*l] * &rows[i * rest.len() + j]));
                    if sum != &r[*c] * over {
                        return Some(false);
                    }
                }
            }
            // Entries in front of a leading one
            Some(!over.is_zero() && (0..rank).all(|i| rest.iter().enumerate().all(|(j, c)| *c > guess.leads[i] || rows[i * rest.len() + j].is_zero())))
        };
        let made = together(bits, each, |f| {
            let s = shape(f, image(f, &sorted), rank, wide);
            // A prime may divide the determinant, or a number that is zero modulo the first one only.
            if s.leads != guess.leads {
                return if s.leads.len() == rank && s.leads < guess.leads { Step::Stop } else { Step::Skip };
            }
            if s.rows[rank..].iter().flatten().any(|x| *x != 0) {
                return Step::Stop;
            }
            // With the determinant of these rows and columns as denominator the entries are determinants too.
            Step::Use(std::iter::once(s.det).chain(s.rows[..rank].iter().flat_map(|r| rest.iter().map(|c| f.mul(s.det, r[*c])))).collect())
        }, Some(&check))?;
        let Some(made) = made else {
            first += 1;
            continue;
        };
        let mut made = made.into_iter();
        let det = made.next()?;
        let sign = det.is_neg();
        let over = det.abs();
        let mut rows = vec![vec![Int::ZERO; wide]; rank];
        for (row, lead) in rows.iter_mut().zip(&guess.leads) {
            row[*lead] = over.clone();
            for c in &rest {
                let x = made.next()?;
                row[*c] = if sign { -x } else { x };
            }
        }
        return Some(Reduced { rows, over, leads: guess.leads });
    }
}
/// (x, d) with a x = d b and d above 0 for a square matrix `a`: `a^-1 b` is x/d, perhaps not in lowest terms. The first
/// `None`: the budget is gone; the second: the determinant is 0.
pub fn solve_whole(a: &Matrix<Int>, b: &Matrix<Int>) -> Option<Option<(Matrix<Int>, Int)>> {
    let n = a.len();
    let both: Matrix<Int> = a.iter().zip(b).map(|(x, y)| x.iter().chain(y).cloned().collect()).collect();
    let r = reduced_whole(&both)?;
    if r.leads.len() < n || r.leads.last().is_some_and(|c| *c >= n) {
        return Some(None);
    }
    Some(Some((r.rows.into_iter().map(|x| x[n..].to_vec()).collect(), r.over)))
}
/// The coefficients of the determinant of x - m, lowest first. `None`: the budget is gone.
pub fn characteristic_whole(m: &Matrix<Int>) -> Option<Vec<Int>> {
    let n = m.len();
    // The coefficient of x^(n-k) adds up the determinants of all k rows with the same columns: together they are at most
    // the product of 1 + the length of a row.
    let bits = m.iter().map(|r| r.iter().fold(Int::ZERO, |s, x| s + x * x).bits().div_ceil(2) + 1).sum();
    let across = turned(m);
    let mut v = together(bits, image_cost(m) + 2 * (n * n * n) as u64, |f| {
        // Hessenberg's form h, zeros below the first diagonal under the main one, with a l = l h for a matrix l that has
        // ones on its diagonal and zeros above: one column after the other, from products with columns of a
        let mut a = image(f, &across);
        let mut h = vec![vec![0; n]; n];
        let mut ls: Vec<Vec<u64>> = vec![(0..n).map(|i| (i == 0) as u64).collect()];
        for k in 0..n {
            let mut w = vec![0; n];
            for (column, l) in a.iter().zip(&ls[k]).filter(|x| *x.1 != 0) {
                f.add_to(&mut w, column, *l);
            }
            for (i, l) in ls.iter().enumerate() {
                w[i] = f.red(w[i]);
                h[i][k] = w[i];
                f.add_to(&mut w[i + 1..], &l[i + 1..], f.sub(0, h[i][k]));
            }
            if k + 1 == n {
                break;
            }
            w.iter_mut().for_each(|x| *x = f.red(*x));
            let mut next = vec![0; n];
            next[k + 1] = 1;
            if let Some(j) = (k + 1..n).find(|j| w[*j] != 0) {
                w.swap(j, k + 1);
                a.swap(j, k + 1);
                a.iter_mut().chain(&mut ls).for_each(|r| r.swap(j, k + 1));
                h[k + 1][k] = w[k + 1];
                let by = f.inv(w[k + 1]);
                next[k + 2..].iter_mut().zip(&w[k + 2..]).for_each(|(x, y)| *x = f.mul(*y, by));
            }
            ls.push(next);
        }
        // The polynomials of the first k rows and columns, each from those before
        let mut ps: Vec<Vec<u64>> = vec![vec![1]];
        for k in 0..n {
            let mut p = vec![0; k + 2];
            p[1..].copy_from_slice(&ps[k]);
            f.add_to(&mut p, &ps[k], f.sub(0, h[k][k]));
            let mut below = 1;
            for i in (0..k).rev() {
                below = f.mul(below, h[i + 1][i]);
                if below == 0 {
                    break;
                }
                f.add_to(&mut p, &ps[i], f.sub(0, f.mul(below, h[i][k])));
            }
            p.iter_mut().for_each(|x| *x = f.red(*x));
            ps.push(p);
        }
        Step::Use(ps.pop().unwrap_or_default())
    }, None)??;
    v.truncate(n + 1);
    Some(v)
}

#[cfg(test)]
mod tests {
    use super::*;
    use quod_num::{Integers, Rat, Rationals};
    fn m(v: &[&[i64]]) -> Matrix<Int> {
        v.iter().map(|r| r.iter().map(|x| Int::from(*x)).collect()).collect()
    }
    fn times(a: &Matrix<Int>, b: &Matrix<Int>) -> Matrix<Int> {
        let b = turned(b);
        a.iter().map(|r| b.iter().map(|c| r.iter().zip(c).fold(Int::ZERO, |s, (x, y)| Integers.add(&s, &(x * y)))).collect()).collect()
    }
    fn det(a: &Matrix<Int>) -> Rat {
        determinant(&Rationals, &a.iter().map(|r| r.iter().map(|x| Rat::from(x.clone())).collect()).collect()).unwrap()
    }
    #[test]
    fn both_forms_multiply_out_again() {
        // SymPy 1.14, smith_normal_form, gives 2, 2, 156
        let (_, d, _) = smith(&m(&[&[2, 4, 4], &[-6, 6, 12], &[10, 4, 16]])).unwrap();
        assert_eq!(d, m(&[&[2, 0, 0], &[0, 2, 0], &[0, 0, 156]]));
        let mut seed = 7u64;
        let mut next = || { seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); (seed >> 40) as i64 % 11 - 5 };
        for k in 0..400 {
            let (r, c) = (1 + k % 4, 1 + k / 4 % 4);
            let a: Matrix<Int> = (0..r).map(|_| (0..c).map(|_| Int::from(next())).collect()).collect();
            let (u, h) = hermite(&a).unwrap();
            assert_eq!(times(&u, &a), h);
            assert_eq!(det(&u).abs(), Rat::one());
            let mut last = None;
            for (i, row) in h.iter().enumerate() {
                let lead = row.iter().position(|x| !x.is_zero());
                if let Some(j) = lead {
                    assert!(i == 0 || last < Some(j) && last.is_some(), "a staircase");
                    assert!(!row[j].is_neg() && h[..i].iter().all(|r| !r[j].is_neg() && r[j] < row[j]));
                }
                assert!(lead.is_none() || i == 0 || last.is_some());
                last = lead;
            }
            let (u, d, v) = smith(&a).unwrap();
            assert_eq!(times(&times(&u, &a), &v), d);
            assert_eq!((det(&u).abs(), det(&v).abs()), (Rat::one(), Rat::one()));
            for i in 0..r {
                for j in 0..c {
                    assert!(if i == j { !d[i][j].is_neg() } else { d[i][j].is_zero() });
                }
                if i > 0 && i < c {
                    assert!(if d[i - 1][i - 1].is_zero() { d[i][i].is_zero() } else { d[i][i].divrem(&d[i - 1][i - 1]).1.is_zero() });
                }
            }
        }
    }
    fn seeded(seed: &mut u64, rows: usize, columns: usize, most: i64) -> Matrix<Int> {
        let mut next = || { *seed = seed.wrapping_mul(6364136223846793005).wrapping_add(1442695040888963407); Int::from((*seed >> 1) as i64 % (2 * most + 1) - most) };
        (0..rows).map(|_| (0..columns).map(|_| next()).collect()).collect()
    }
    fn fractions(a: &Matrix<Int>) -> Matrix<Rat> {
        a.iter().map(|r| r.iter().map(|x| Rat::from(x.clone())).collect()).collect()
    }
    /// The forms modulo primes against the ones over the fractions.
    #[test]
    fn images_modulo_primes_agree_with_fractions() {
        let mut seed = 21u64;
        for k in 0..300usize {
            let (r, c) = (1 + k % 7, 1 + k / 7 % 8);
            let most = [1, 3, 1000, i64::MAX / 4][k % 4];
            let mut a = seeded(&mut seed, r, c, most);
            if k % 3 == 0 {
                // A product has a low rank.
                let low = 1 + k % 2;
                a = times(&seeded(&mut seed, r, low, most.min(1 << 20)), &seeded(&mut seed, low, c, 5));
            }
            if k % 5 == 0 {
                a.iter_mut().for_each(|r| r[0] = Int::ZERO);
            }
            let (rows, leads) = reduced(&Rationals, &fractions(&a)).unwrap();
            let got = reduced_whole(&a).unwrap();
            assert_eq!(got.leads, leads, "{a:?}");
            assert!(got.over > Int::ZERO);
            for (x, y) in got.rows.iter().zip(&rows) {
                assert!(x.iter().zip(y).all(|(x, y)| Rat::new(x.clone(), got.over.clone()) == *y));
            }
            assert!(rows[leads.len()..].iter().flatten().all(|x| Rationals.is_zero(x)) && got.rows.len() == leads.len());
            if r == c {
                assert_eq!(Rat::from(determinant_whole(&a).unwrap()), det(&a));
                let b = seeded(&mut seed, r, 2, 9);
                match solve_whole(&a, &b).unwrap() {
                    None => assert!(det(&a).is_zero()),
                    Some((x, d)) => {
                        assert!(d > Int::ZERO);
                        assert_eq!(times(&a, &x), b.iter().map(|r| r.iter().map(|y| y * &d).collect()).collect::<Matrix<Int>>());
                    }
                }
                // The polynomial at a few numbers against determinants
                let p = characteristic_whole(&a).unwrap();
                assert_eq!((p.len(), p.last().unwrap().is_one()), (r + 1, true));
                for at in [-2i64, 0, 1, 10] {
                    let at = Int::from(at);
                    let less: Matrix<Int> = (0..r).map(|i| (0..r).map(|j| if i == j { &at - &a[i][j] } else { -&a[i][j] }).collect()).collect();
                    assert_eq!(p.iter().rev().fold(Int::ZERO, |s, c| &(&s * &at) + c), determinant_whole(&less).unwrap());
                }
            }
        }
        assert_eq!(determinant_whole(&vec![]), Some(Int::ONE));
        assert_eq!(characteristic_whole(&vec![]), Some(vec![Int::ONE]));
    }
    /// The first primes divide these numbers: the shape they show is wrong.
    #[test]
    fn primes_that_mislead() {
        let p = |i| Int::from(big_prime(i).p);
        let (z, one) = (Int::ZERO, Int::ONE);
        for i in 0..3 {
            for a in [
                vec![vec![p(i), one.clone()], vec![z.clone(), one.clone()]],
                vec![vec![p(0) * p(1) * p(i), one.clone(), z.clone()], vec![z.clone(), p(i), one.clone()]],
                vec![vec![one.clone(), one.clone()], vec![one.clone(), one.clone() + p(i)]],
                vec![vec![p(0), p(0)], vec![p(0), p(0)]],
            ] {
                let (rows, leads) = reduced(&Rationals, &fractions(&a)).unwrap();
                let got = reduced_whole(&a).unwrap();
                assert_eq!(got.leads, leads);
                assert!(got.rows.iter().flatten().zip(rows.iter().flatten()).all(|(x, y)| Rat::new(x.clone(), got.over.clone()) == *y));
            }
        }
        assert!(work::limited(1000, || reduced_whole(&vec![vec![Int::ONE.shl(9000); 40]; 40])).0.is_none());
    }
}
