//! Matrices that turn, mirror, stretch and shear, matrices with names, and what there is to say about one.
use crate::{read::*, tool::*};
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;

fn grid(n: usize, m: usize, f: impl Fn(usize, usize) -> Expr) -> Expr {
    Expr::list((0..n).map(|i| Expr::list((0..m).map(|j| f(i, j)).collect())).collect())
}
pub fn rotation(cx: &mut Cx, a: &[Expr]) -> R {
    rough(cx, &a[0]);
    let m = ask(cx, "Simplify[{{Cos[tt], -Sin[tt]}, {Sin[tt], Cos[tt]}}]", &[("tt", &a[0])])?;
    cx.note("It turns counterclockwise, and the vector stands on its right as a column");
    done(m)
}
/// O. Rodrigues (1840)
pub fn rotation_about(cx: &mut Cx, a: &[Expr]) -> R {
    rough(cx, &a[0]);
    rough(cx, &a[1]);
    let l = ask(cx, "Simplify[Sqrt[vv.vv]]", &[("vv", &a[1])])?;
    if zero(&l) { return cx.refuse(No::Undefined, "The zero vector is no axis: it has no direction") }
    let u = part(&ask(cx, "Simplify[vv/ll]", &[("vv", &a[1]), ("ll", &l)])?);
    if u.len() != 3 { return cx.refuse(No::Unsupported, "The direction of this axis could not be found") }
    let m = ask(cx, "Simplify[Cos[tt] IdentityMatrix[3] + (1 - Cos[tt]) {{xx xx, xx yy, xx zz}, {xx yy, yy yy, yy zz}, {xx zz, yy zz, zz zz}} + Sin[tt] {{0, -zz, yy}, {zz, 0, -xx}, {-yy, xx, 0}}]", &[("tt", &a[0]), ("xx", &u[0]), ("yy", &u[1]), ("zz", &u[2])])?;
    cx.note("If the thumb of the right hand points along the axis, the fingers show which way it turns");
    done(m)
}
pub fn reflection(cx: &mut Cx, a: &[Expr]) -> R {
    rough(cx, &a[0]);
    let q = ask(cx, "Simplify[vv.vv]", &[("vv", &a[0])])?;
    if zero(&q) { return cx.refuse(No::Undefined, "The zero vector has no direction, so there is no mirror") }
    let v = part(&a[0]);
    let m = grid(v.len(), v.len(), |i, j| put("dd - 2 xx yy/qq", &[("dd", &Expr::from((i == j) as i64)), ("xx", &v[i]), ("yy", &v[j]), ("qq", &q)]));
    let m = ask(cx, "Simplify[mm]", &[("mm", &m)])?;
    cx.note("The mirror goes through the origin and is perpendicular to this vector");
    done(m)
}
/// The mirror is the line through the origin along this vector.
pub fn mirror_line(cx: &mut Cx, a: &[Expr]) -> R {
    let q = part(&a[0]);
    let n = Expr::list(vec![put("-yy", &[("yy", &q[1])]), q[0].clone()]);
    let n = ask(cx, "Simplify[nn]", &[("nn", &n)])?;
    let r = reflection(cx, &[n])?;
    Ok(r)
}
pub fn scaling(cx: &mut Cx, a: &[Expr]) -> R {
    rough(cx, &a[0]);
    let v = part(&a[0]);
    done(grid(v.len(), v.len(), |i, j| if i == j { v[i].clone() } else { Expr::from(0) }))
}
pub fn shearing(cx: &mut Cx, a: &[Expr]) -> R {
    let k = match a[1].as_str() { Some("x") => true, Some("y") => false, _ => return cx.refuse(No::Input, "The direction is \"x\" or \"y\"") };
    rough(cx, &a[0]);
    let (n, z, m) = (Expr::from(1), Expr::from(0), a[0].clone());
    done(if k { Expr::list(vec![Expr::list(vec![n.clone(), m]), Expr::list(vec![z, n])]) } else { Expr::list(vec![Expr::list(vec![n.clone(), z]), Expr::list(vec![m, n])]) })
}
/// Roll about x first, then pitch about y, then yaw about z, all about fixed axes.
pub fn attitude(cx: &mut Cx, a: &[Expr]) -> R {
    a[..3].iter().for_each(|x| rough(cx, x));
    let m = ask(cx, "Simplify[{{Cos[cc], -Sin[cc], 0}, {Sin[cc], Cos[cc], 0}, {0, 0, 1}}.{{Cos[bb], 0, Sin[bb]}, {0, 1, 0}, {-Sin[bb], 0, Cos[bb]}}.{{1, 0, 0}, {0, Cos[aa], -Sin[aa]}, {0, Sin[aa], Cos[aa]}}]", &[("aa", &a[0]), ("bb", &a[1]), ("cc", &a[2])])?;
    cx.note("Rz(yaw) . Ry(pitch) . Rx(roll): first the roll about x, then the pitch about y, then the yaw about z, about axes that stand still. Other books use other orders, and the result is another one");
    done(m)
}
pub fn attitude_angles(cx: &mut Cx, a: &[Expr]) -> R {
    let m = &a[0];
    let off = ask(cx, "N[Max[Abs[Flatten[Transpose[mm].mm - IdentityMatrix[3]]]]]", &[("mm", m)])?;
    let det = ask(cx, "N[Det[mm]]", &[("mm", m)])?;
    let (Some(off), Some(det)) = (value(cx, &off), value(cx, &det)) else { return cx.refuse(No::Input, "This needs a matrix of numbers") };
    if off > 1e-3 || det < 0.0 { return cx.refuse(No::Undefined, "This matrix is no rotation: its columns have to be perpendicular, of length 1, and its determinant 1") }
    let at = |i: usize, j: usize| m.at(i).and_then(|r| r.at(j)).unwrap_or_else(|| Expr::from(0));
    let down = value(cx, &at(2, 0)).unwrap_or(0.0);
    rough(cx, m);
    let locked = down.abs() > 1.0 - 1e-9;
    let roll = if locked { Expr::from(0) } else { ask(cx, "Simplify[ArcTan[xx, yy]]", &[("xx", &at(2, 2)), ("yy", &at(2, 1))])? };
    let pitch = ask(cx, "Simplify[ArcTan[Sqrt[xx^2 + yy^2], -zz]]", &[("xx", &at(0, 0)), ("yy", &at(1, 0)), ("zz", &at(2, 0))])?;
    let pitch = if locked { put(if down < 0.0 { "Pi/2" } else { "-Pi/2" }, &[]) } else { pitch };
    let yaw = if locked { ask(cx, "Simplify[ArcTan[xx, -yy]]", &[("xx", &at(1, 1)), ("yy", &at(0, 1))])? } else { ask(cx, "Simplify[ArcTan[xx, yy]]", &[("xx", &at(0, 0)), ("yy", &at(1, 0))])? };
    if locked { cx.note("With a pitch of 90 degrees roll and yaw do the same, so the roll was set to 0") }
    cx.note("For the order Rz(yaw) . Ry(pitch) . Rx(roll), about axes that stand still");
    let mut o = vec![];
    for (n, x) in [("roll", roll), ("pitch", pitch), ("yaw", yaw)] { let Some(d) = degrees(cx, &x)? else { return cx.refuse(No::Input, "This needs a matrix of numbers") }; o.push(rule(n, unit(d))); }
    done(Expr::list(o))
}
// ---------- questions ----------
pub fn orthogonal(cx: &mut Cx, a: &[Expr]) -> R {
    let d = ask(cx, "Simplify[Transpose[mm].mm - IdentityMatrix[nn]]", &[("mm", &a[0]), ("nn", &Expr::from(a[0].len() as i64))])?;
    let v: Vec<Expr> = part(&d).iter().flat_map(part).collect();
    if v.iter().all(zero) { return done(Expr::bool(true)) }
    let size: Vec<Option<f64>> = v.iter().map(|x| value(cx, x)).collect();
    if size.iter().flatten().any(|x| x.abs() > 1e-9) { return done(Expr::bool(false)) }
    if a[0].any(&mut |t| t.as_real().is_some()) && size.iter().all(Option::is_some) { rough(cx, &a[0]); cx.note("Up to the rounding of the decimals"); return done(Expr::bool(true)) }
    cx.refuse(No::Unsupported, "Whether this holds for all values of the letters could not be decided")
}
pub fn properties(cx: &mut Cx, a: &[Expr]) -> R {
    let m = &a[0];
    let (n, k) = (m.len(), m.at(0).map_or(0, |r| r.len()));
    if n > 12 || k > 12 { return cx.refuse(No::Unsupported, "At most 12 rows and columns here") }
    rough(cx, m);
    let yes = |b: bool| s(if b { "yes" } else { "no" });
    let mut o = vec![rule("size", s(format!("{n} x {k}")))];
    let r = ask(cx, "MatrixRank[mm]", &[("mm", m)])?;
    o.push(rule("rank", r));
    if n != k { o.push(rule("square", yes(false))); return done(Expr::list(o)) }
    let d = ask(cx, "Simplify[Det[mm]]", &[("mm", m)])?;
    let t = ask(cx, "Simplify[Tr[mm]]", &[("mm", m)])?;
    let turned = ask(cx, "Transpose[mm]", &[("mm", m)])?;
    let even = ask(cx, "Simplify[mm - tt]", &[("mm", m), ("tt", &turned)])?;
    let odd = ask(cx, "Simplify[mm + tt]", &[("mm", m), ("tt", &turned)])?;
    let none = |e: &Expr| part(e).iter().flat_map(part).all(|x| zero(&x));
    let cells: Vec<Vec<Expr>> = part(m).iter().map(part).collect();
    let empty = |f: &dyn Fn(usize, usize) -> bool| (0..n).all(|i| (0..n).all(|j| !f(i, j) || zero(&cells[i][j])));
    let flat = d.variables().is_empty();
    o.extend([rule("determinant", d.clone()), rule("trace", t)]);
    if flat { o.push(rule("has an inverse", yes(!zero(&d)))) }
    o.push(rule("symmetric", yes(none(&even))));
    if none(&odd) { o.push(rule("skew-symmetric", yes(true))) }
    if empty(&|i, j| i != j) { o.push(rule("diagonal", yes(true))) } else if empty(&|i, j| i > j) { o.push(rule("upper triangular", yes(true))) } else if empty(&|i, j| i < j) { o.push(rule("lower triangular", yes(true))) }
    if flat {
        if let Some(q) = cx.quietly(&call("OrthogonalMatrixQ", &[m]), 5_000_000)? { o.push(rule("orthogonal", yes(q.is_sym("True")))) }
        if none(&even) { for (f, w) in [("PositiveDefiniteMatrixQ", "positive definite"), ("NegativeDefiniteMatrixQ", "negative definite")] { if cx.quietly(&call(f, &[m]), 5_000_000)?.is_some_and(|q| q.is_sym("True")) { o.push(rule(w, yes(true))) } } }
        if let Some(e) = cx.quietly(&call("Eigenvalues", &[m]), 20_000_000)?.filter(|e| e.is_list() && e.size() < 60) { o.push(rule("eigenvalues", e)) }
    }
    done(Expr::list(o))
}
pub fn singular(cx: &mut Cx, a: &[Expr]) -> R {
    let v = ask(cx, "SingularValueDecomposition[N[mm]]", &[("mm", &a[0])])?;
    if v.len() != 3 || !v.is_list() { return cx.refuse(No::Unsupported, "This matrix could not be taken apart. It has to consist of numbers") }
    cx.rests_on(quod_area::Basis::Machine);
    cx.note("The matrix is U . S . Transpose[V]. Columns of U and V that belong together may both change their sign, so other programs may show other signs. SingularValueList gives the values in S exactly");
    done(Expr::list(part(&v).into_iter().zip(["U", "S", "V"]).map(|(m, n)| rule(n, m)).collect()))
}
// ---------- matrices with names ----------
pub fn hilbert(_: &mut Cx, a: &[Expr]) -> R {
    let n = a[0].as_i64().unwrap_or(1) as usize;
    done(grid(n, n, |i, j| Expr::frac(1, (i + j + 1) as i64)))
}
pub fn vandermonde(cx: &mut Cx, a: &[Expr]) -> R {
    let v = part(&a[0]);
    rough(cx, &a[0]);
    let m = grid(v.len(), v.len(), |i, j| if j == 0 { Expr::from(1) } else { put("xx^nn", &[("xx", &v[i]), ("nn", &Expr::from(j as i64))]) });
    let m = ask(cx, "mm", &[("mm", &m)])?;
    cx.note("Each row has the powers of one number, from 0 on");
    done(m)
}
pub fn toeplitz(_: &mut Cx, a: &[Expr]) -> R {
    let v = part(&a[0]);
    done(grid(v.len(), v.len(), |i, j| v[i.abs_diff(j)].clone()))
}
pub fn hankel(_: &mut Cx, a: &[Expr]) -> R {
    let v = part(&a[0]);
    done(grid(v.len(), v.len(), |i, j| v.get(i + j).cloned().unwrap_or_else(|| Expr::from(0))))
}
pub fn circulant(cx: &mut Cx, a: &[Expr]) -> R {
    let v = part(&a[0]);
    let n = v.len();
    cx.note("Each row is the one above it, moved one place to the right. Some books build it from the first column");
    done(grid(n, n, |i, j| v[(n + j - i) % n].clone()))
}
/// J. Sylvester (1867)
pub fn hadamard(cx: &mut Cx, a: &[Expr]) -> R {
    let n = a[0].as_i64().unwrap_or(1) as usize;
    if !n.is_power_of_two() { return cx.refuse(No::Unsupported, "This builds the ones of Sylvester, whose size is a power of 2: 1, 2, 4, 8") }
    cx.note("Entries 1 and -1, as signal processing writes it. HadamardMatrix in the Wolfram Language divides by the root of the size");
    done(grid(n, n, |i, j| Expr::from(1 - 2 * ((i & j).count_ones() as i64 % 2))))
}
pub fn pauli(cx: &mut Cx, a: &[Expr]) -> R {
    done(put(match a[0].as_i64() { Some(0) => "{{1, 0}, {0, 1}}", Some(1) => "{{0, 1}, {1, 0}}", Some(2) => "{{0, -I}, {I, 0}}", Some(3) => "{{1, 0}, {0, -1}}", _ => return cx.refuse(No::Input, "There are three: 1 for x, 2 for y, 3 for z") }, &[]))
}
pub fn cross_matrix(cx: &mut Cx, a: &[Expr]) -> R {
    let v = part(&a[0]);
    let m = ask(cx, "{{0, -zz, yy}, {zz, 0, -xx}, {-yy, xx, 0}}", &[("xx", &v[0]), ("yy", &v[1]), ("zz", &v[2])])?;
    done(m)
}
/// 1 for x, 2 for y, 3 for z
pub fn spin(t: &str) -> Option<Expr> {
    match quod_area::fold(t.trim()).as_str() { "x" | "1" => Some(1), "y" | "2" => Some(2), "z" | "3" => Some(3), _ => None }.map(Expr::from)
}
// ---------- the main directions of data ----------
/// The eigenvalues of a symmetric matrix and its perpendicular vectors, by the turns of C. Jacobi, largest first.
fn jacobi(mut m: Vec<Vec<f64>>) -> Vec<(f64, Vec<f64>)> {
    let n = m.len();
    let mut v: Vec<Vec<f64>> = (0..n).map(|i| (0..n).map(|j| (i == j) as i64 as f64).collect()).collect();
    for _ in 0..100 {
        let off: f64 = (0..n).flat_map(|i| (0..i).map(move |j| (i, j))).map(|(i, j)| m[i][j] * m[i][j]).sum();
        let all: f64 = m.iter().flatten().map(|x| x * x).sum();
        if off <= 1e-32 * all { break }
        for p in 0..n { for q in p + 1..n {
            if m[p][q] == 0.0 { continue }
            let t = (m[q][q] - m[p][p]) / (2.0 * m[p][q]);
            let t = if t == 0.0 { 1.0 } else { t.signum() / (t.abs() + (t * t + 1.0).sqrt()) };
            let c = 1.0 / (t * t + 1.0).sqrt();
            let s = t * c;
            for k in 0..n { let (x, y) = (m[k][p], m[k][q]); m[k][p] = c * x - s * y; m[k][q] = s * x + c * y; }
            for k in 0..n { let (x, y) = (m[p][k], m[q][k]); m[p][k] = c * x - s * y; m[q][k] = s * x + c * y; }
            for r in v.iter_mut() { let (x, y) = (r[p], r[q]); r[p] = c * x - s * y; r[q] = s * x + c * y; }
        } }
    }
    let mut o: Vec<(f64, Vec<f64>)> = (0..n).map(|k| (m[k][k], v.iter().map(|r| r[k]).collect())).collect();
    o.sort_by(|a, b| b.0.total_cmp(&a.0));
    // The largest part is positive, so that the direction does not depend on the way it was found
    for (_, v) in o.iter_mut() { let big = v.iter().copied().fold(0.0, |a: f64, b| if b.abs() > a.abs() + 1e-12 { b } else { a }); if big < 0.0 { v.iter_mut().for_each(|x| *x = -*x) } }
    o
}
pub struct Main { pub centre: Vec<f64>, pub ways: Vec<(f64, Vec<f64>)>, pub rows: Vec<Vec<f64>> }
pub fn main_of(cx: &mut Cx, e: &Expr) -> R<Main> {
    let rows: Vec<Vec<f64>> = part(e).iter().map(|r| part(r).iter().filter_map(quod_area::draw::num).collect()).collect();
    let (n, k) = (rows.len() as f64, rows[0].len());
    cx.spend((rows.len() * k * k * 4) as u64 + 100_000)?;
    let centre: Vec<f64> = (0..k).map(|j| rows.iter().map(|r| r[j]).sum::<f64>() / n).collect();
    let m = (0..k).map(|i| (0..k).map(|j| rows.iter().map(|r| (r[i] - centre[i]) * (r[j] - centre[j])).sum::<f64>() / (n - 1.0)).collect()).collect();
    cx.rests_on(quod_area::Basis::Machine);
    Ok(Main { centre, ways: jacobi(m), rows })
}
pub fn main_directions(cx: &mut Cx, a: &[Expr]) -> R {
    let m = main_of(cx, &a[0])?;
    let all: f64 = m.ways.iter().map(|w| w.0).sum();
    if all <= 0.0 { return cx.refuse(No::Undefined, "All points are the same, so there is no direction") }
    let list = |v: &[f64]| Expr::list(v.iter().map(|x| Expr::real(*x + 0.0)).collect());
    let first = quod_area::forms::figure(100.0 * m.ways[0].0 / all);
    cx.note(say!("The first direction holds {first}% of all spread. The columns were centred and not scaled: if they have different units, divide each by its standard deviation first", first));
    cx.note("The sign of a direction means nothing. Here its largest part is positive");
    done(Expr::list(vec![rule("directions", Expr::list(m.ways.iter().map(|w| list(&w.1)).collect())), rule("variances", list(&m.ways.iter().map(|w| w.0.max(0.0)).collect::<Vec<_>>())), rule("share of the spread", list(&m.ways.iter().map(|w| w.0.max(0.0) / all).collect::<Vec<_>>())), rule("centre", list(&m.centre))]))
}
pub fn invertible(cx: &mut Cx, a: &[Expr]) -> R {
    let d = ask(cx, "Simplify[Det[mm]]", &[("mm", &a[0])])?;
    rough(cx, &a[0]);
    if zero(&d) { cx.note("Its determinant is 0"); return done(Expr::bool(false)) }
    if d.variables().is_empty() {
        if d.as_real().is_some_and(|x| x.abs() < 1e-9) { cx.note("The determinant is so near 0 that rounding may hide a 0") }
        cx.note(say!("Its determinant is {d}, and not 0", d));
        return done(Expr::bool(true));
    }
    cx.refuse(No::Unsupported, say!("That depends on the letters: it has an inverse wherever {d} is not 0", d))
}
