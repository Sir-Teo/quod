//! Lists of measurements: quantiles, how two of them go together, moments, and sums of products along a list.
use super::order::exact;
use super::seq::*;
use super::R;
use crate::prov::Basis::*;
use crate::registry::{attr::*, f, Function, Out};
use crate::{Cx, Kind, Stop};
use quod_expr::{sym, Data, Expr};
use quod_num::{Int, Rat};

/// Definitions in the language itself, for functions that are formulas in others.
pub(super) const PRELUDE: &str = "\
Quartiles[l_List]:=Quantile[l,{1/4,1/2,3/4},{{1/2,0},{0,1}}];\
InterquartileRange[l_List]:=Quantile[l,3/4,{{1/2,0},{0,1}}]-Quantile[l,1/4,{{1/2,0},{0,1}}];\
GeometricMean[l:{__}]:=(Times@@l)^(1/Length[l]);\
HarmonicMean[l:{__}]:=Length[l]/Total[1/l];\
RootMeanSquare[l_List]:=Sqrt[Mean[l^2]];\
MeanDeviation[l_List]:=Mean[Abs[l-Mean[l]]];\
MedianDeviation[l_List]:=Median[Abs[l-Median[l]]];\
CentralMoment[l_List,r_]:=Mean[(l-Mean[l])^r];\
Moment[l_List,r_]:=Mean[l^r];\
Skewness[l_List]:=CentralMoment[l,3]/CentralMoment[l,2]^(3/2);\
Kurtosis[l_List]:=CentralMoment[l,4]/CentralMoment[l,2]^2;\
Standardize[l_List]:=(l-Mean[l])/StandardDeviation[l]";

const fn formula(name: &'static str, usage: &'static str, lo: usize, hi: usize) -> Function {
    f(name, usage).attrs(STANDS).args(lo, hi)
}
pub(super) const FUNCTIONS: &[Function] = &[
    f("Quantile", "Quantile[l, q] is the least element that at least the part q of the numbers does not exceed; Quantile[l, q, {{a, b}, {c, d}}] goes between neighbours").args(2, 3).run(Exact, |cx, a| if a[0].is_list() && a[0].at(0).is_some_and(|r| r.is_list()) { Ok(said(if a.len() > 2 { "Map[Quantile[#,a2,a3]&,Transpose[a1]]" } else { "Map[Quantile[#,a2]&,Transpose[a1]]" }, a)) } else { quantile(cx, a) })
        .examples(&[("Quantile[{1,2,3,4,5,6,7},1/2]", "4"), ("Quantile[{1,2,3,4},{1/4,3/4}]", "{1,3}"), ("Quantile[{1,2,3,4},1/2,{{1/2,0},{0,1}}]", "5/2")]),
    formula("Quartiles", "the values that divide the numbers in order into four equal parts", 1, 1).examples(&[("Quartiles[{1,2,3,4}]", "{3/2,5/2,7/2}")]),
    formula("InterquartileRange", "the distance from the first to the third quartile", 1, 1).examples(&[("InterquartileRange[{1,2,3,4}]", "2")]),
    formula("GeometricMean", "the n-th root of the product of n numbers", 1, 1).examples(&[("GeometricMean[{2,8}]", "4")]),
    formula("HarmonicMean", "one over the average of 1/x", 1, 1).examples(&[("HarmonicMean[{1,2}]", "4/3")]),
    formula("RootMeanSquare", "the square root of the average square", 1, 1).examples(&[("RootMeanSquare[{1,7}]", "5")]),
    formula("MeanDeviation", "the average distance from the average", 1, 1).examples(&[("MeanDeviation[{1,3}]", "1")]),
    formula("MedianDeviation", "the median distance from the median", 1, 1).examples(&[("MedianDeviation[{1,2,4}]", "1")]),
    formula("Moment", "Moment[l, r] is the average of the powers x^r", 2, 2).examples(&[("Moment[{1,2,3},2]", "14/3")]),
    formula("CentralMoment", "CentralMoment[l, r] is the average of (x - Mean[l])^r", 2, 2).examples(&[("CentralMoment[{1,2,3},2]", "2/3")]),
    formula("Skewness", "how far the numbers lean to one side", 1, 1).examples(&[("Skewness[{0,0,3}]", "1/Sqrt[2]")]),
    formula("Kurtosis", "how heavy the ends are: 3 for the normal distribution", 1, 1).examples(&[("Kurtosis[{1,2,3}]", "3/2")]),
    formula("Standardize", "the numbers moved and scaled to have average 0 and standard deviation 1", 1, 1).examples(&[("Standardize[{1,2,3}]", "{-1,0,1}")]),
    f("Covariance", "Covariance[a, b] says how two lists go up and down together; Covariance[m] is the matrix for the columns of m").args(1, 2).run(Exact, |cx, a| together(cx, a, false))
        .examples(&[("Covariance[{1,2,3},{2,4,7}]", "5/2")]),
    f("Correlation", "Correlation[a, b] is the covariance in units of both standard deviations, from -1 to 1; Correlation[m] is the matrix for the columns of m").args(1, 2).run(Exact, |cx, a| together(cx, a, true))
        .examples(&[("Correlation[{1,2,3},{2,4,6}]", "1")]),
    f("ListConvolve", "ListConvolve[k, l] lists the sums of k[[i]] l[[j]] with the same i + j, where k fits; {a, b} as third argument says where k begins and ends").args(2, 4).run(Exact, |cx, a| slide(cx, a, "ListConvolve", true))
        .examples(&[("ListConvolve[{x,y},{a,b,c}]", "{b x+a y,c x+b y}"), ("ListConvolve[{1,1},{1,2,1},{1,-1},0]", "{1,3,3,1}")]),
    f("ListCorrelate", "ListCorrelate[k, l] lists the sums of k[[i]] l[[j]] with the same j - i, where k fits").args(2, 4).run(Exact, |cx, a| slide(cx, a, "ListCorrelate", false))
        .examples(&[("ListCorrelate[{x,y},{a,b,c}]", "{a x+b y,b x+c y}")]),
];

fn quantile(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(x) = super::numbers::sorted(cx, &a[0], "Quantile")? else { return Ok(Out::Same) };
    let mut p = [Rat::zero(), Rat::zero(), Rat::one(), Rat::zero()];
    if let Some(m) = a.get(2) {
        let rows: Option<Vec<Rat>> = m.args_if(sym::LIST).filter(|r| r.len() == 2 && r.iter().all(|r| r.is_list() && r.len() == 2)).and_then(|r| r.iter().flat_map(|r| [r.at(0), r.at(1)]).map(|x| x?.as_rat()).collect());
        match rows {
            Some(r) => p = r.try_into().expect("four numbers"),
            None => return cx.refuse(Kind::Input, "The parameters of Quantile are written {{a, b}, {c, d}}, with numbers"),
        }
    }
    let n = Rat::from(x.len() as i64);
    let one = |cx: &mut Cx, q: &Expr| -> Result<Option<Expr>, Stop> {
        let machine = q.as_real().is_some();
        let Some(q) = exact(q) else { return Ok(None) };
        if q.is_neg() || q > Rat::one() {
            return cx.refuse(Kind::Input, format!("{q} is not between 0 and 1"));
        }
        // Between the elements next to a + (n + b) q, as far as c + d times the rest says.
        let mut at = &p[0] + &(&(&n + &p[1]) * &q);
        if machine {
            // 0.1 is a little more than 1/10, and yet a tenth of 10 numbers is meant to be 1 of them.
            cx.machine();
            at = Rat::from_f64(at.to_f64()).unwrap_or(at);
        }
        let (below, up) = (at.floor(), -(-&at).floor());
        let get = |k: &Int| x[k.to_i64().unwrap_or(0).clamp(1, x.len() as i64) as usize - 1].clone();
        let rest = &p[2] + &(&p[3] * &(&at - &Rat::from(below.clone())));
        let (lo, hi) = (get(&below), get(&up));
        if at.is_int() || lo == hi || rest.is_zero() {
            return Ok(Some(lo));
        }
        if rest.is_one() {
            return Ok(Some(hi));
        }
        let far = Expr::fn2(sym::PLUS, hi, Expr::fn2(sym::TIMES, (-1).into(), lo.clone()));
        Ok(Some(Expr::fn2(sym::PLUS, lo, Expr::fn2(sym::TIMES, Expr::rat(rest), far))))
    };
    if a[1].is_list() {
        let mut v = vec![];
        for k in 0..a[1].len() {
            match one(cx, &a[1].at(k).unwrap())? {
                Some(e) => v.push(e),
                None => return Ok(Out::Same),
            }
        }
        return Ok(Out::Eval(Expr::list(v)));
    }
    Ok(one(cx, &a[1])?.map_or(Out::Same, Out::Eval))
}

fn row(cx: &mut Cx, e: &Expr) -> Result<Vec<Expr>, Stop> {
    cx.spend(e.len() as u64)?;
    Ok((0..e.len()).map(|k| e.at(k).unwrap()).collect())
}
fn together(cx: &mut Cx, a: &[Expr], scaled: bool) -> R {
    let name = if scaled { "Correlation" } else { "Covariance" };
    for x in a {
        if !listed(cx, x, name)? {
            return Ok(Out::Same);
        }
    }
    if let [m] = a {
        let rows = row(cx, m)?;
        let n = rows.first().map_or(0, |r| if r.is_list() { r.len() } else { 0 });
        if n == 0 || rows.iter().any(|r| !r.is_list() || r.len() != n) {
            return cx.refuse(Kind::Input, format!("{name} of one argument needs a matrix with one column for each quantity"));
        }
        cx.spend((n * n + n * rows.len()) as u64)?;
        let columns: Vec<Expr> = (0..n).map(|j| Expr::list(rows.iter().map(|r| r.at(j).unwrap()).collect())).collect();
        return Ok(Out::Eval(Expr::list(columns.iter().map(|x| Expr::list(columns.iter().map(|y| Expr::call(name, vec![x.clone(), y.clone()])).collect())).collect())));
    }
    let (x, y) = (row(cx, &a[0])?, row(cx, &a[1])?);
    if x.len() != y.len() {
        return cx.refuse(Kind::Input, format!("{name} needs two lists of the same length"));
    }
    if x.len() < 2 {
        return cx.refuse(Kind::Undefined, format!("{name} needs at least two pairs of numbers"));
    }
    let n = x.len() as i64;
    cx.spend(32 * n as u64)?;
    let machine = |v: &[Expr]| v.iter().any(|x| x.as_real().is_some());
    if machine(&x) || machine(&y) {
        if let (Some((p, s)), Some((q, t))) = (super::numbers::away(cx, &x)?, super::numbers::away(cx, &y)?) {
            let sum = |u: &[f64], v: &[f64]| u.iter().zip(v).map(|(a, b)| a * b).sum::<f64>();
            let (mut c, size) = (sum(&p, &q), (sum(&p, &p) * sum(&q, &q)).sqrt());
            if size > 0.0 && c.abs() < 1e-12 * size {
                // The terms cancel, and a 0 has to be a true one: the sum is made without rounding.
                cx.spend(200 * n as u64)?;
                let all = |v: &[Expr], unit: f64| -> Vec<Rat> { v.iter().map(|x| exact(x).unwrap_or(Rat::zero()) / Rat::from_f64(unit).unwrap_or(Rat::one())).collect() };
                let (x, y) = (all(&x, s), all(&y, t));
                let add = |v: &[Rat]| v.iter().try_fold(Rat::zero(), |s, x| s.try_add(x));
                let r = add(&x.iter().zip(&y).map(|(a, b)| a * b).collect::<Vec<Rat>>()).zip(add(&x).zip(add(&y)));
                let (both, (a, b)) = cx.afford(r)?;
                let r = both - a * b / Rat::from(n);
                c = r.to_f64();
                if !r.is_zero() && !c.is_normal() {
                    return super::numbers::beyond(cx, c);
                }
            }
            if scaled {
                let v = c / size;
                return if v.is_finite() { Ok(Out::Done(Expr::real(v.clamp(-1.0, 1.0)))) } else { cx.refuse(Kind::Undefined, format!("{name} has no value here: one of the lists does not vary")) };
            }
            let v = c / (n - 1) as f64 * s * t;
            return if c != 0.0 && !v.is_normal() { super::numbers::beyond(cx, v) } else { Ok(Out::Done(Expr::real(v))) };
        }
    }
    if !super::numbers::all_real(cx, &x)? || !super::numbers::all_real(cx, &y)? {
        return if x.iter().chain(&y).any(|v| v.bloom() != 0) { Ok(Out::Same) } else { cx.refuse(Kind::Unsupported, format!("{name} needs real numbers here")) };
    }
    let product = |x: &[Expr], y: &[Expr]| {
        let sum = |v: &[Expr]| Expr::of(sym::PLUS, v.to_vec());
        let both = Expr::of(sym::PLUS, x.iter().zip(y).map(|(a, b)| Expr::fn2(sym::TIMES, a.clone(), b.clone())).collect());
        Expr::fn1(sym::EXPAND, Expr::fn2(sym::PLUS, both, Expr::of(sym::TIMES, vec![Expr::frac(-1, n), sum(x), sum(y)])))
    };
    let c = product(&x, &y);
    if !scaled {
        return Ok(Out::Eval(Expr::fn2(sym::TIMES, Expr::frac(1, n - 1), c)));
    }
    let (p, q) = (cx.value(&product(&x, &x))?, cx.value(&product(&y, &y))?);
    if p.is_int(0) || q.is_int(0) {
        return cx.refuse(Kind::Undefined, "There is no correlation with a list whose elements are all the same");
    }
    Ok(Out::Eval(Expr::fn2(sym::TIMES, c, Expr::fn2(sym::POWER, Expr::fn2(sym::TIMES, p, q), Expr::frac(-1, 2)))))
}

/// Sums of products of the kernel `k` with a stretch of the list, moved along it.
fn slide(cx: &mut Cx, a: &[Expr], name: &str, turned: bool) -> R {
    if !listed(cx, &a[0], name)? || !listed(cx, &a[1], name)? {
        return Ok(Out::Same);
    }
    let (m, n) = (a[0].len() as i64, a[1].len() as i64);
    if m == 0 || n == 0 {
        return cx.refuse(Kind::Input, format!("{name} needs lists that are not empty"));
    }
    if [&a[0], &a[1]].iter().any(|l| (0..l.len()).any(|k| l.at(k).unwrap().is_list())) {
        return cx.refuse(Kind::Unsupported, format!("{name} works along one list, not on matrices"));
    }
    // Where in the kernel the first and the last element of the list stand.
    let mut ends = if turned { (m, 1) } else { (1, m) };
    if let Some(e) = a.get(2) {
        let place = |e: Option<Expr>| e.and_then(|e| e.as_i64()).map(|k| if k < 0 { m + 1 + k } else { k }).filter(|k| (1..=m).contains(k));
        let v = if e.is_list() && e.len() == 2 { (place(e.at(0)), place(e.at(1))) } else { (place(Some(e.clone())), place(Some(e.clone()))) };
        let (Some(p), Some(q)) = v else { return cx.refuse(Kind::Input, format!("{} does not say where the list begins and ends in a kernel of {m} elements", e.text(60).0)) };
        ends = (p, q);
    }
    let zero = Expr::from(0);
    // Past the ends the list begins again, or there is the value given.
    let pad = match a.get(3) {
        Some(p) if p.is_list() && p.is_empty() => Some(None),
        Some(p) if p.is_list() => return cx.refuse(Kind::Unsupported, format!("{name} can continue a list with one value, or not at all: {{}}")),
        Some(p) => Some(Some(p)),
        None => None,
    };
    // Output number s is the sum of k[[r]] l[[s - r]] or k[[r]] l[[s + r]].
    let (from, to) = if turned { (1 + ends.0, n + ends.1) } else { (1 - ends.0, n - ends.1) };
    if to < from {
        return Ok(Out::Done(Expr::list(vec![])));
    }
    let size = (to - from + 1) as u64;
    cx.spend(size.saturating_mul(m as u64).saturating_mul(2))?;
    let at = |s: i64, r: i64| if turned { s - r } else { s + r };
    if let (Some(Data::F64(k)), Some(Data::F64(l))) = (a[0].as_packed().map(|p| p.data()), a[1].as_packed().map(|p| p.data())) {
        let fill = match pad {
            Some(Some(p)) => p.as_real().or(p.as_i64().map(|p| p as f64)),
            _ => Some(0.0),
        };
        if let Some(fill) = fill {
            cx.machine();
            // Did a product vanish that nothing larger was added to?
            let mut gone = false;
            let one = |s: i64| {
                let mut small = false;
                let v = (1..=m).map(|r| {
                    let j = at(s, r);
                    let x = if (1..=n).contains(&j) { l[j as usize - 1] } else if pad.is_none() { l[(j - 1).rem_euclid(n) as usize] } else { fill };
                    let p = k[r as usize - 1] * x;
                    small |= p.abs() < f64::MIN_POSITIVE && k[r as usize - 1] != 0.0 && x != 0.0;
                    p
                }).sum::<f64>();
                gone |= small && v.abs() < 1e-290;
                v
            };
            let v: Vec<f64> = (from..=to).map(one).collect();
            if gone {
                return super::numbers::beyond(cx, 0.0);
            }
            if v.iter().all(|x| x.is_finite()) {
                return Ok(Out::Done(Expr::reals(v)));
            }
        }
    }
    let _room = cx.reserve(size.saturating_mul(m as u64).saturating_mul(32))?;
    cx.spend(size.saturating_mul(m as u64).saturating_mul(8))?;
    let (k, l) = (row(cx, &a[0])?, row(cx, &a[1])?);
    let term = |s: i64, r: i64| {
        let j = at(s, r);
        let x = match pad {
            _ if (1..=n).contains(&j) => &l[j as usize - 1],
            None => &l[(j - 1).rem_euclid(n) as usize],
            Some(Some(p)) => p,
            Some(None) => return zero.clone(),
        };
        Expr::fn2(sym::TIMES, k[r as usize - 1].clone(), x.clone())
    };
    let mut out = vec![];
    for s in from..=to {
        cx.spend(8 * m as u64)?;
        out.push(Expr::of(sym::PLUS, (1..=m).map(|r| term(s, r)).collect()));
    }
    Ok(Out::Eval(Expr::list(out)))
}
