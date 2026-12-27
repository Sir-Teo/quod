//! Matrices with exact entries: rows made simple over a field, and the forms of Hermite and Smith over the whole numbers.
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
}
