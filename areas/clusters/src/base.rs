//! The points that all methods take, how far two of them are apart, and what the scale of the columns does.
use quod_area::forms::{figure, said};
use quod_area::tables::Table;
use quod_area::{draw::num, say, Cx, No, Out, R};
use quod_expr::Expr;

pub fn s(t: impl Into<String>) -> Expr {
    Expr::str(t)
}
pub fn rule(k: &str, v: Expr) -> Expr {
    Expr::call("Rule", vec![s(k), v])
}
pub fn list(v: Vec<Expr>) -> Expr {
    Expr::list(v)
}
/// 0.1 + 0.2 without what is only rounding, so that a sum of squares of whole numbers is one.
pub fn real(x: f64) -> Expr {
    let mut v = [x];
    quod_area::forms::clean(&mut v, x.abs());
    Expr::real(v[0])
}
/// The product of sizes as an amount of work. A usize of the browser has 32 bits, and a million rows go beyond them.
pub fn effort(v: &[usize]) -> u64 {
    v.iter().fold(1, |a, b| a.saturating_mul(*b as u64))
}
pub fn many(n: usize, one: &str) -> String {
    if n == 1 { format!("1 {one}") } else { format!("{n} {one}s") }
}
/// a, b and c
pub fn joined(v: &[String]) -> String {
    match v { [] => String::new(), [a] => a.clone(), [a @ .., b] => format!("{} and {b}", a.join(", ")) }
}
/// What a method found, with the call that found it. Names that nobody needs to read are kept under it.
pub fn findings(call: &str, a: &[Expr], says: String, mut rows: Vec<Expr>, hidden: Vec<Expr>) -> Out {
    let names = hidden.iter().map(|r| Expr::call("Rule", vec![r.args()[0].clone(), s("")])).collect();
    rows.insert(0, rule("Says", s(says)));
    rows.extend(hidden);
    rows.push(rule("Names", list(names)));
    Out::Done(Expr::call("Findings", vec![Expr::call("Hold", vec![Expr::call(call, a.to_vec())]), list(rows)]))
}
/// The call behind a result: its name and its arguments.
pub fn made(e: &Expr) -> Option<(&'static str, &[Expr])> {
    let c = e.args_of("Findings")?.first()?.args_of("Hold")?.first()?;
    Some((c.head_name()?, c.args()))
}
pub fn part<'e>(e: &'e Expr, name: &str) -> Option<&'e Expr> {
    said(e.args_of("Findings")?.get(1)?, name)
}

/// Rows of numbers. `names` are those of the columns, `who` those of the points if they have some.
pub struct Points {
    pub names: Vec<String>,
    pub x: Vec<Vec<f64>>,
    pub who: Vec<String>,
}
/// A missing number is none here, and `points` leaves out its point.
fn coordinates(e: &Expr) -> Option<Vec<f64>> {
    let one = |e: &Expr| if e.head_name() == Some("Missing") { Some(f64::NAN) } else { num(e) };
    if !e.is_list() { return one(e).map(|x| vec![x]) }
    if e.is_empty() { None } else { (0..e.len()).map(|k| one(&e.at(k)?)).collect() }
}
/// The points of a list, with their names if they are written as rules.
fn listed(e: &Expr) -> Option<Points> {
    if !e.is_list() || e.is_empty() { return None }
    let (mut x, mut who) = (vec![], vec![]);
    for k in 0..e.len() {
        let p = e.at(k)?;
        match p.args_of("Rule") {
            Some([n, p]) => { who.push(n.as_str()?.to_string()); x.push(coordinates(p)?); }
            _ => x.push(coordinates(&p)?),
        }
    }
    let d = x[0].len();
    (x.iter().all(|p| p.len() == d) && (who.is_empty() || who.len() == x.len())).then(|| Points { names: (1..=d).map(|k| if d == 1 { "value".into() } else if d < 4 { ["x", "y", "z"][k - 1].into() } else { format!("column {k}") }).collect(), x, who })
}
pub fn is_points(e: &Expr) -> bool {
    // Points of unequal length are points too: `points` says what is wrong with them
    let loose = |e: &Expr| e.is_list() && (0..e.len()).all(|k| e.at(k).and_then(|p| coordinates(&p)).is_some());
    e.len() > 1 && (loose(e) || listed(e).is_some()) || Table::of(e).is_some_and(|t| t.columns.iter().any(|c| c.kind == "number"))
}
/// The points, and from a table its columns of numbers. A row with a gap is left out, which is said.
pub fn points(cx: &mut Cx, e: &Expr) -> R<Points> {
    cx.spend(20 * e.size())?;
    if let Some(mut p) = listed(e) {
        let whole: Vec<usize> = (0..p.x.len()).filter(|k| p.x[*k].iter().all(|x| !x.is_nan())).collect();
        if whole.len() < p.x.len() {
            if whole.len() < 2 { return cx.refuse(No::Input, "Fewer than two points have all their numbers") }
            cx.note(say!("{n} of {all} points have a missing number and were left out", n = p.x.len() - whole.len(), all = p.x.len()));
            p.x = whole.iter().map(|k| p.x[*k].clone()).collect();
            if !p.who.is_empty() { p.who = whole.iter().map(|k| p.who[*k].clone()).collect() }
        }
        return Ok(p)
    }
    let Some(t) = Table::of(e) else { return cx.refuse(No::Input, "This needs points with equally many numbers each, such as {{1, 2}, {3, 5}}, or a table with columns of numbers") };
    let c: Vec<_> = t.columns.iter().filter_map(|c| Some((c, c.numbers()?))).collect();
    if c.is_empty() { return cx.refuse(No::Input, "The table has no column of numbers") }
    let whole: Vec<usize> = (0..t.rows).filter(|r| c.iter().all(|c| c.1[*r].is_finite())).collect();
    if whole.len() < t.rows { cx.note(say!("{n} of {all} rows have a gap in a column that is used and were left out", n = t.rows - whole.len(), all = t.rows)) }
    if whole.len() < 2 { return cx.refuse(No::Input, "Fewer than two rows have a number in every column that is used") }
    let other: Vec<String> = t.columns.iter().filter(|c| c.kind != "number").map(|c| c.name.clone()).collect();
    let names: Vec<String> = c.iter().map(|c| c.0.name.clone()).collect();
    if !other.is_empty() { cx.note(say!("Only the columns of numbers are used: {names}. Not used: {other}", names = joined(&names), other = joined(&other))) }
    // One column of names that are all different says who the points are
    let who = t.columns.iter().find(|c| c.kind == "text" && c.gaps.is_empty()).map(|c| (0..t.rows).filter_map(|r| c.at(r)?.as_str().map(String::from)).collect::<Vec<_>>());
    let who = who.filter(|w| { let mut v = w.clone(); v.sort(); v.dedup(); v.len() == w.len() && w.len() == t.rows });
    Ok(Points { names, x: whole.iter().map(|r| c.iter().map(|c| c.1[*r]).collect()).collect(), who: who.map_or(vec![], |w| whole.iter().map(|r| w[*r].clone()).collect()) })
}
/// (1, 2.5), or the number alone.
pub fn place(p: &[f64]) -> String {
    if let [x] = p { figure(*x) } else { format!("({})", p.iter().map(|x| figure(*x)).collect::<Vec<_>>().join(", ")) }
}
impl Points {
    pub fn who(&self, k: usize) -> String {
        self.who.get(k).cloned().unwrap_or_else(|| place(&self.x[k]))
    }
    pub fn wide(&self) -> usize {
        self.names.len()
    }
    /// Mean and standard deviation of every column, divided by n - 1.
    pub fn spread(&self) -> Vec<(f64, f64)> {
        (0..self.wide()).map(|j| {
            let v: Vec<f64> = self.x.iter().map(|p| p[j]).collect();
            let m = v.iter().sum::<f64>() / v.len() as f64;
            (m, (v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (v.len().max(2) - 1) as f64).sqrt())
        }).collect()
    }
}
/// The points in the scale in which distances are taken. A column with large numbers counts for more than one with small
/// ones, and nobody sees it in the answer, so it is always said.
pub fn scaled(cx: &mut Cx, p: &Points, how: &Expr) -> Vec<Vec<f64>> {
    let c = p.spread();
    match how.as_str() {
        Some("Standard") => {
            cx.note("Every column was scaled first: its mean was taken away and the rest divided by its standard deviation, so all columns count alike");
            p.x.iter().map(|q| q.iter().zip(&c).map(|(x, c)| if c.1 > 0.0 { (x - c.0) / c.1 } else { 0.0 }).collect()).collect()
        }
        Some("Range") => {
            cx.note("Every column was scaled first, its smallest value to 0 and its largest to 1, so all columns count alike");
            let ends: Vec<[f64; 2]> = (0..p.wide()).map(|j| p.x.iter().fold([f64::MAX, f64::MIN], |e, q| [e[0].min(q[j]), e[1].max(q[j])])).collect();
            p.x.iter().map(|q| q.iter().zip(&ends).map(|(x, e)| if e[1] > e[0] { (x - e[0]) / (e[1] - e[0]) } else { 0.0 }).collect()).collect()
        }
        _ => {
            warn(cx, p, &c);
            p.x.clone()
        }
    }
}
fn warn(cx: &mut Cx, p: &Points, c: &[(f64, f64)]) {
    if p.wide() < 2 { return }
    let by = |k: &usize, l: &usize| c[*k].1.total_cmp(&c[*l].1);
    let (Some(big), Some(small)) = ((0..c.len()).max_by(by), (0..c.len()).filter(|k| c[*k].1 > 0.0).min_by(by)) else { return };
    let times = c[big].1 / c[small].1;
    if times >= 3.0 {
        cx.note(say!("The columns were taken as they are. {big} spreads {times} times as much as {small}, so it decides nearly everything. Scale -> \"Standard\" lets all columns count alike", big = p.names[big], small = p.names[small], times = figure(times)));
    } else {
        cx.note("The columns were taken as they are, without scaling");
    }
}

// ---------- distances ----------
/// Name, words for it, and what it is.
pub const DISTANCES: &[(&str, &str, &str)] = &[
    ("Euclidean", "euclidean|euclid|straight line|l2|euclidian", "the straight way"),
    ("Manhattan", "manhattan|city block|cityblock|taxicab|taxi cab|taxi|l1", "along the axes, as in a town with square blocks"),
    ("Chessboard", "chessboard|chebyshev|chebychev|tchebychev|maximum|max norm|l infinity|king", "the largest of the differences"),
    ("SquaredEuclidean", "squared euclidean|squared", "the square of the straight way"),
    ("Canberra", "canberra", "the differences, each divided by the sizes of both numbers"),
    ("BrayCurtis", "bray curtis|bray-curtis", "all differences together, divided by all sums"),
    ("Cosine", "cosine", "1 less the cosine of the angle between the two directions"),
    ("Correlation", "correlation", "1 less the correlation of the two rows"),
];
pub fn is_distance(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| DISTANCES.iter().any(|d| d.0 == t))
}
/// Machine numbers. `None` where a distance has no value, as an angle to a point at 0.
pub fn far(how: &str, u: &[f64], v: &[f64]) -> Option<f64> {
    let d = || u.iter().zip(v).map(|(a, b)| (a - b).abs());
    let angle = |u: &[f64], v: &[f64]| {
        let dot = |a: &[f64], b: &[f64]| a.iter().zip(b).map(|(a, b)| a * b).sum::<f64>();
        let long = (dot(u, u) * dot(v, v)).sqrt();
        (long > 0.0).then(|| (1.0 - dot(u, v) / long).max(0.0))
    };
    Some(match how {
        "Manhattan" => d().sum(),
        "Chessboard" => d().fold(0.0, f64::max),
        "SquaredEuclidean" => d().map(|x| x * x).sum(),
        "Canberra" => u.iter().zip(v).map(|(a, b)| if a.abs() + b.abs() > 0.0 { (a - b).abs() / (a.abs() + b.abs()) } else { 0.0 }).sum(),
        "BrayCurtis" => { let all = u.iter().zip(v).map(|(a, b)| (a + b).abs()).sum::<f64>(); if all > 0.0 { d().sum::<f64>() / all } else { return None } }
        "Cosine" => return angle(u, v),
        "Correlation" => {
            let off = |u: &[f64]| { let m = u.iter().sum::<f64>() / u.len() as f64; u.iter().map(|x| x - m).collect::<Vec<_>>() };
            return angle(&off(u), &off(v));
        }
        _ => d().map(|x| x * x).sum::<f64>().sqrt(),
    })
}
/// The whole table of distances. It grows with the square of the number of points.
pub fn table(cx: &mut Cx, x: &[Vec<f64>], how: &str) -> R<Vec<Vec<f64>>> {
    let n = x.len();
    if n > 5000 { return cx.refuse(No::Unsupported, "This method compares every point with every other one, and takes at most 5000 points") }
    cx.spend(effort(&[n, n, x[0].len() + 2]))?;
    let _room = cx.room(effort(&[8, n, n]))?;
    let mut m = vec![vec![0.0; n]; n];
    for i in 0..n {
        for j in 0..i {
            let Some(d) = far(how, &x[i], &x[j]) else { return cx.refuse(No::Undefined, "This distance looks at directions, and one of the points has none: all its numbers are 0, or for Correlation all equal") };
            (m[i][j], m[j][i]) = (d, d);
        }
    }
    Ok(m)
}
/// The exact distance of two points, as a formula that the kernel works out.
pub fn distance(cx: &mut Cx, a: &[Expr], how: &str) -> R {
    let (u, v) = (&a[0], &a[1]);
    if u.len() != v.len() { return cx.refuse(No::Input, say!("The first point has {m} numbers and the second {n}. Points of one space have equally many", m = u.len(), n = v.len())) }
    if u.is_empty() { return cx.refuse(No::Input, "A point needs at least one number") }
    let c = |h: &str, a: Vec<Expr>| Expr::call(h, a);
    let of = |f: &dyn Fn(Expr, Expr) -> Expr| (0..u.len()).filter_map(|k| Some(f(u.at(k)?, v.at(k)?))).collect::<Vec<_>>();
    let less = |a: Expr, b: Expr| c("Plus", vec![a, c("Times", vec![Expr::from(-1), b])]);
    let (size, square) = (|e: Expr| c("Abs", vec![e]), |e: Expr| c("Power", vec![e, Expr::from(2)]));
    let over = |a: Expr, b: Expr| c("Times", vec![a, c("Power", vec![b, Expr::from(-1)])]);
    let sum = |v: Vec<Expr>| c("Plus", v);
    let zero = |cx: &mut Cx, e: &Expr| -> R<bool> { let v = cx.value(e)?; Ok(v.is_int(0) || num(&v) == Some(0.0)) };
    // The cosine of the angle between two rows
    let angle = |cx: &mut Cx, u: Vec<Expr>, v: Vec<Expr>| -> R<Expr> {
        let dot = |a: &[Expr], b: &[Expr]| sum(a.iter().zip(b).map(|(a, b)| c("Times", vec![a.clone(), b.clone()])).collect());
        let long = c("Times", vec![dot(&u, &u), dot(&v, &v)]);
        if zero(cx, &long)? { return cx.refuse(No::Undefined, "One of the two has no direction: all its numbers are 0, or for a correlation all equal") }
        Ok(over(dot(&u, &v), c("Sqrt", vec![long])))
    };
    let all = |e: &Expr| (0..e.len()).filter_map(|k| e.at(k)).collect::<Vec<_>>();
    Ok(Out::Eval(match how {
        "Manhattan" => sum(of(&|a, b| size(less(a, b)))),
        "Chessboard" => c("Max", of(&|a, b| size(less(a, b)))),
        "SquaredEuclidean" => sum(of(&|a, b| square(less(a, b)))),
        "Canberra" => {
            let mut t = vec![];
            for (a, b) in all(u).into_iter().zip(all(v)) {
                let both = c("Plus", vec![size(a.clone()), size(b.clone())]);
                if !zero(cx, &both)? { t.push(over(size(less(a, b)), both)) }
            }
            sum(t)
        }
        "BrayCurtis" => {
            let below = sum(of(&|a, b| size(c("Plus", vec![a, b]))));
            if zero(cx, &below)? { return cx.refuse(No::Undefined, "All sums of the two rows are 0, so there is nothing to divide by") }
            over(sum(of(&|a, b| size(less(a, b)))), below)
        }
        "CosineSimilarity" => angle(cx, all(u), all(v))?,
        "Cosine" => { let e = angle(cx, all(u), all(v))?; less(Expr::from(1), e) }
        "Correlation" => {
            let off = |e: &Expr| { let m = over(sum(all(e)), Expr::from(e.len() as i64)); all(e).into_iter().map(|x| less(x, m.clone())).collect::<Vec<_>>() };
            let e = angle(cx, off(u), off(v))?;
            less(Expr::from(1), e)
        }
        _ => c("Sqrt", vec![sum(of(&|a, b| square(less(a, b))))]),
    }))
}
pub fn minkowski(cx: &mut Cx, a: &[Expr]) -> R {
    if a[0].len() != a[1].len() || a[0].is_empty() { return cx.refuse(No::Input, "Both points need equally many numbers") }
    if num(&a[2]).is_none_or(|p| p < 1.0) { return cx.refuse(No::Input, "p has to be 1 or more: below 1 the way over a third point can be shorter than the straight one, so it is no distance") }
    let c = |h: &str, a: Vec<Expr>| Expr::call(h, a);
    let t = (0..a[0].len()).filter_map(|k| Some(c("Power", vec![c("Abs", vec![c("Plus", vec![a[0].at(k)?, c("Times", vec![Expr::from(-1), a[1].at(k)?])])]), a[2].clone()]))).collect();
    Ok(Out::Eval(c("Power", vec![c("Plus", t), c("Power", vec![a[2].clone(), Expr::from(-1)])])))
}
pub fn matrix(cx: &mut Cx, a: &[Expr]) -> R {
    let p = points(cx, &a[0])?;
    if p.x.len() > 1000 { return cx.refuse(No::Unsupported, "The table of distances is written out for at most 1000 points") }
    let x = scaled(cx, &p, &a[2]);
    let m = table(cx, &x, a[1].as_str().unwrap_or(""))?;
    Ok(Out::Done(list(m.into_iter().map(|r| list(r.into_iter().map(real).collect())).collect())))
}
