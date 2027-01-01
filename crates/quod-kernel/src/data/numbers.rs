//! Lists of numbers: ranges, sums, averages, extremes, counting, and the digits of numbers.
use super::order::{by_size, exact};
use super::seq::*;
use super::R;
use crate::prov::{guard, Basis::*, Val};
use crate::registry::{attr::*, f, Function, Out};
use crate::{Cx, Kind, Stop};
use quod_expr::{sym, Data, Expr, Node};
use quod_num::{Int, Rat};

pub(super) const FUNCTIONS: &[Function] = &[
    f("Range", "Range[n] is {1, ..., n}; Range[a, b, d] goes from a to b in steps of d, and a may be a name if b - a is a number").attrs(LISTABLE).args(1, 3).run(Exact, range).examples(&[("Range[3]", "{1,2,3}"), ("Range[1,2,1/2]", "{1,3/2,2}")]),
    f("ConstantArray", "ConstantArray[c, n] is a list of n times c; {m, n} gives rows").args(2, 2).parts(|cx, a| {
        let n = a[1].expr();
        let Some(d) = (if n.is_list() { (0..n.len()).map(|k| n.at(k)?.as_i64()).collect::<Option<Vec<_>>>() } else { n.as_i64().map(|n| vec![n]) }) else { return Ok(Out::Same) };
        if d.iter().any(|n| *n < 0) || d.len() > 64 {
            return cx.refuse(Kind::Input, "The shape of an array is a list of lengths");
        }
        let total = d.iter().fold(1u64, |t, n| t.saturating_mul(*n as u64));
        cx.spend(total)?;
        let _room = cx.reserve(total.saturating_mul(16))?;
        cx.owes(&a[1].firm());
        cx.owes(&a[0].prov().whole());
        Ok(Out::Done(d.iter().rev().fold(a[0].expr().clone(), |e, n| pack(vec![e; *n as usize]))))
    }).examples(&[("ConstantArray[c,3]", "{c,c,c}"), ("ConstantArray[0,{2,2}]", "{{0,0},{0,0}}")]),
    f("UnitVector", "UnitVector[n, k] has 1 at place k and 0 elsewhere").args(1, 2).run(Exact, |cx, a| {
        let (n, k) = match a {
            [k] => (Some(2), k.as_i64()),
            [n, k] => (n.as_i64(), k.as_i64()),
            _ => unreachable!("one or two arguments"),
        };
        let (Some(n), Some(k)) = (n, k) else { return Ok(Out::Same) };
        if k < 1 || k > n {
            return cx.refuse(Kind::Input, format!("There is no place {k} among {n}"));
        }
        cx.spend(n as u64)?;
        let _room = cx.reserve(8 * n as u64)?;
        Ok(Out::Done(Expr::ints((1..=n).map(|i| (i == k) as i64).collect())))
    }).examples(&[("UnitVector[3,2]", "{0,1,0}")]),
    f("Total", "Total[l] is the sum of the elements; Total[l, n] adds up n levels").args(1, 2).parts(total).examples(&[("Total[{1,2,3}]", "6"), ("Total[{{1,2},{3,4}},2]", "10")]),
    f("Multinomial", "Multinomial[a, b, c] is (a + b + c)!/(a! b! c!): in how many ways things can be put into groups of these sizes").run(Exact, |cx, a| {
        if !a.iter().all(|x| x.as_int().is_some_and(|n| !n.is_neg())) {
            return if a.iter().any(|x| cx.is_open(x)) { Ok(Out::Same) } else { cx.refuse(Kind::Input, "Multinomial needs whole numbers that are not negative") };
        }
        // One group after the other is chosen from what is left.
        let mut left = quod_num::Int::ZERO;
        let mut v = vec![];
        for x in a {
            left = &left + x.as_int().unwrap();
            cx.spend(4 + left.bits() as u64 / 64)?;
            v.push(Expr::call("Binomial", vec![Expr::int(left.clone()), x.clone()]));
        }
        Ok(Out::Eval(Expr::of(sym::TIMES, v)))
    }).examples(&[("Multinomial[1,2,1]", "12"), ("Multinomial[]", "1")]),
    f("Mean", "the average").args(1, 1).parts(|cx, a| {
        let Some(n) = some(cx, &a[0], "Mean")? else { return Ok(Out::Same) };
        let sum = sum(cx, &a[0])?;
        Ok(Out::Eval(Expr::fn2(sym::TIMES, Expr::frac(1, n), sum)))
    }).examples(&[("Mean[{1,2,4}]", "7/3")]),
    f("Median", "the middle of the numbers in order; of a matrix that of each column").args(1, 1).run(Exact, |cx, a| {
        if columns(cx, &a[0])? {
            return Ok(said("Map[Median,Transpose[a1]]", a));
        }
        let Some(x) = sorted(cx, &a[0], "Median")? else { return Ok(Out::Same) };
        let n = x.len();
        if n % 2 == 1 {
            return Ok(Out::Done(x[n / 2].clone()));
        }
        Ok(Out::Eval(Expr::fn2(sym::TIMES, Expr::frac(1, 2), Expr::fn2(sym::PLUS, x[n / 2 - 1].clone(), x[n / 2].clone()))))
    }).examples(&[("Median[{1,5,2}]", "2"), ("Median[{1,2}]", "3/2")]),
    f("Variance", "how far the numbers are from their average: the sum of the squares over n - 1").args(1, 1).run(Exact, |cx, a| if columns(cx, &a[0])? { Ok(said("Map[Variance,Transpose[a1]]", a)) } else { variance(cx, &a[0]) }).examples(&[("Variance[{1,2,4}]", "7/3")]),
    f("StandardDeviation", "the square root of the variance").args(1, 1).run(Exact, |cx, a| if columns(cx, &a[0])? { Ok(said("Map[StandardDeviation,Transpose[a1]]", a)) } else { deviation(cx, &a[0]) }).examples(&[("StandardDeviation[{1,3}]", "Sqrt[2]")]),
    f("Accumulate", "Accumulate[l] is the list of the sums of the first 1, 2, ... elements").args(1, 1).parts(accumulate).examples(&[("Accumulate[{a,b,c}]", "{a,a+b,a+b+c}")]),
    f("Differences", "the differences of neighbours; Differences[l, n] n times, and Differences[l, n, d] of elements d apart").args(1, 3).parts(|cx, a| if a.len() > 2 { told("Nest[Drop[#,a3]-Drop[#,-a3]&,a1,a2]", a) } else { neighbours(cx, a, "Differences", |x, y| Expr::fn2(sym::PLUS, y, Expr::fn2(sym::TIMES, Expr::from(-1), x))) }).examples(&[("Differences[{1,4,9}]", "{3,5}"), ("Differences[{1,4,9},2]", "{2}")]),
    f("Ratios", "the quotients of neighbours").args(1, 2).parts(|cx, a| neighbours(cx, a, "Ratios", |x, y| Expr::fn2(sym::TIMES, y, Expr::fn2(sym::POWER, x, Expr::from(-1))))).examples(&[("Ratios[{1,2,6}]", "{2,3}")]),
    f("MinMax", "MinMax[l] is {Min[l], Max[l]}").args(1, 2).run(Exact, |cx, a| {
        if !listy(cx, &a[0], "MinMax")? {
            return Ok(Out::Same);
        }
        let e = |s, k: Option<Expr>| k.map_or(Expr::fn1(s, a[0].clone()), |k| Expr::fn2(sym::PLUS, Expr::fn1(s, a[0].clone()), k));
        let d = a.get(1);
        Ok(Out::Eval(Expr::list(vec![e(sym::MIN, d.map(|d| Expr::fn2(sym::TIMES, Expr::from(-1), d.clone()))), e(sym::MAX, d.cloned())])))
    }).examples(&[("MinMax[{3,1,2}]", "{1,3}")]),
    f("Clip", "Clip[x, {a, b}] is x, but at least a and at most b").attrs(NUMERIC).args(1, 3).run(Exact, clip).examples(&[("Clip[7,{1,5}]", "5"), ("Clip[{-3,1/2,3}]", "{-1,1/2,1}")]),
    f("Rescale", "Rescale[x, {a, b}, {c, d}] takes a to c and b to d").args(1, 3).run(Exact, rescale).examples(&[("Rescale[{1,2,5}]", "{0,1/4,1}"), ("Rescale[5,{0,10}]", "1/2")]),
    f("BinCounts", "BinCounts[l, {a, b, d}] counts the numbers from a to b in bins of width d").args(1, 2).run(Exact, |cx, a| bins(cx, a, false)).examples(&[("BinCounts[{1,3,2,1,4},{0,6,2}]", "{2,2,1}")]),
    f("BinLists", "BinLists[l, {a, b, d}] puts the numbers from a to b into bins of width d").args(1, 2).run(Exact, |cx, a| bins(cx, a, true)).examples(&[("BinLists[{1,3,2,1,4},{0,6,2}]", "{{1,1},{3,2},{4}}")]),
    f("Commonest", "the elements that occur most often").args(1, 2).run(Exact, |cx, a| {
        if !listed(cx, &a[0], "Commonest")? {
            return Ok(Out::Same);
        }
        let g = super::assoc::groups(cx, (0..a[0].len()).map(|k| a[0].at(k).unwrap()))?;
        let mut at: Vec<usize> = (0..g.len()).collect();
        at.sort_by_key(|k| std::cmp::Reverse(g[*k].1.len()));
        let n = match a.get(1).map(|n| n.as_i64()) {
            None => at.iter().take_while(|k| g[**k].1.len() == g[at[0]].1.len()).count(),
            Some(Some(n)) if n >= 0 => (n as usize).min(at.len()),
            Some(_) => return Ok(Out::Same),
        };
        let mut at = at[..n].to_vec();
        at.sort_unstable();
        Ok(Out::Done(pack(at.into_iter().map(|k| g[k].0.clone()).collect())))
    }).examples(&[("Commonest[{b,a,b,c}]", "{b}")]),
    f("Nearest", "Nearest[l, x] is the list of the numbers or points in l that are nearest to x; Nearest[l, x, n] of the n nearest").args(2, 3).run(Exact, nearest)
        .examples(&[("Nearest[{1,4,6,9},5]", "{4,6}"), ("Nearest[{{0,0},{3,4}},{1,1}]", "{{0,0}}")]),
    f("MovingAverage", "MovingAverage[l, n] is the list of the averages of n neighbours").args(2, 2).parts(|cx, a| {
        let v = &a[0];
        if !listed(cx, v.expr(), "MovingAverage")? {
            return Ok(Out::Same);
        }
        let Some(n) = a[1].expr().as_i64() else { return Ok(Out::Same) };
        if n < 1 || n as usize > v.len() {
            return cx.refuse(Kind::Input, format!("There are no {n} neighbours among {}", v.len()));
        }
        cx.owes(&a[1].firm());
        Ok(Out::Eval(Expr::fn2(sym::MAP, Expr::sym("Mean"), Expr::call("Partition", vec![v.guarded(), Expr::from(n), Expr::from(1)]))))
    }).examples(&[("MovingAverage[{1,2,4},2]", "{3/2,3}")]),
    f("IntegerDigits", "IntegerDigits[n, b] is the list of the digits of n in base b").attrs(LISTABLE).args(1, 3).run(Exact, |cx, a| {
        let Some((n, b)) = based(cx, a)? else { return Ok(Out::Same) };
        let mut d = digits(cx, &n, &b)?;
        if let Some(k) = a.get(2) {
            let Some(k) = k.as_i64().filter(|k| *k >= 0) else { return Ok(Out::Same) };
            let _room = cx.reserve(8 * k as u64)?;
            cx.spend(k as u64)?;
            let (have, k) = (d.len(), k as usize);
            d = if k > have { std::iter::repeat_n(Int::from(0), k - have).chain(d).collect() } else { d.split_off(have - k) };
        }
        Ok(Out::Done(pack(d.into_iter().map(Expr::int).collect())))
    }).examples(&[("IntegerDigits[123]", "{1,2,3}"), ("IntegerDigits[5,2,4]", "{0,1,0,1}")]),
    f("IntegerLength", "IntegerLength[n, b] is how many digits n has in base b").attrs(LISTABLE).args(1, 2).run(Exact, |cx, a| {
        let Some((n, b)) = based(cx, a)? else { return Ok(Out::Same) };
        Ok(Out::Done(Expr::from(if n.is_zero() { 0 } else { digits(cx, &n, &b)?.len() as i64 })))
    }).examples(&[("IntegerLength[1000]", "4")]),
    f("DigitCount", "DigitCount[n, b, d] is how often the digit d occurs in n").attrs(LISTABLE).args(1, 3).run(Exact, |cx, a| {
        let Some((n, b)) = based(cx, a)? else { return Ok(Out::Same) };
        let d = digits(cx, &n, &b)?;
        let count = |k: &Int| Expr::from(d.iter().filter(|d| *d == k).count() as i64);
        if let Some(k) = a.get(2) {
            return Ok(k.as_int().map_or(Out::Same, |k| Out::Done(count(k))));
        }
        let Some(b) = b.to_i64().filter(|b| *b <= 1000) else { return cx.refuse(Kind::Unsupported, "Say which digit is to be counted") };
        cx.spend(b as u64 * d.len() as u64)?;
        Ok(Out::Done(pack((1..=b).map(|k| count(&Int::from(k % b))).collect())))
    }).examples(&[("DigitCount[2234,10,2]", "2")]),
    f("IntegerReverse", "the number with the digits in reverse order").attrs(LISTABLE).args(1, 2).run(Exact, |cx, a| {
        let Some((n, b)) = based(cx, a)? else { return Ok(Out::Same) };
        let mut d = digits(cx, &n, &b)?;
        d.reverse();
        Ok(Out::Done(Expr::int(undigits(cx, d, &b)?)))
    }).examples(&[("IntegerReverse[120]", "21")]),
    f("FromDigits", "FromDigits[{1, 2}, b] is the number with these digits in base b").args(1, 2).run(Exact, |cx, a| match (a[0].as_str(), a.get(1).and_then(|b| b.as_str())) {
        (Some(s), Some("Roman")) => match from_roman(s) {
            Some(n) => Ok(Out::Done(Expr::from(n))),
            None => cx.refuse(Kind::Input, format!("\"{s}\" is no number in Roman numerals")),
        },
        _ => from_digits(cx, a),
    }).examples(&[("FromDigits[\"XVII\",\"Roman\"]", "17"), ("FromDigits[{1,2,3}]", "123"), ("FromDigits[\"ff\",16]", "255")]),
    f("IntegerString", "IntegerString[n, b, k] writes n in base b, with at least k digits").attrs(LISTABLE).args(1, 3).run(Exact, |cx, a| {
        if a.len() == 2 && a[1].as_str() == Some("Roman") {
            return Ok(said("RomanNumeral[a1]", a));
        }
        let Some((n, b)) = based(cx, a)? else { return Ok(Out::Same) };
        if b.to_i64().is_none_or(|b| b > 36) {
            return cx.refuse(Kind::Input, "There are digits for the bases from 2 to 36");
        }
        let d = digits(cx, &n, &b)?;
        let mut s: String = d.iter().map(|d| char::from_digit(d.to_i64().unwrap() as u32, 36).unwrap()).collect();
        if let Some(k) = a.get(2) {
            let Some(k) = k.as_i64().filter(|k| *k >= 0) else { return Ok(Out::Same) };
            let _room = cx.reserve(k as u64)?;
            cx.spend(k as u64)?;
            s = if k as usize > s.len() { "0".repeat(k as usize - s.len()) + &s } else { s.split_off(s.len() - k as usize) };
        }
        Ok(Out::Done(Expr::str(s)))
    }).examples(&[("IntegerString[255,16]", "\"ff\""), ("IntegerString[7,2,5]", "\"00111\"")]),
    f("BaseForm", "BaseForm[n, b] shows n in base b"),
    f("RomanNumeral", "a number in Roman numerals").attrs(LISTABLE).args(1, 1).run(Exact, |cx, a| {
        let Some(mut n) = a[0].as_i64() else { return Ok(Out::Same) };
        if !(1..=3999).contains(&n) {
            return cx.refuse(Kind::Unsupported, "Roman numerals go from 1 to 3999 here");
        }
        let mut s = String::new();
        for (v, t) in ROMAN {
            while n >= v {
                s.push_str(t);
                n -= v;
            }
        }
        Ok(Out::Done(Expr::str(s)))
    }).examples(&[("RomanNumeral[1994]", "\"MCMXCIV\"")]),
];
const ROMAN: [(i64, &str); 13] = [(1000, "M"), (900, "CM"), (500, "D"), (400, "CD"), (100, "C"), (90, "XC"), (50, "L"), (40, "XL"), (10, "X"), (9, "IX"), (5, "V"), (4, "IV"), (1, "I")];

/// A number as `RomanNumeral` writes it, and no other way: `IC` is not 99.
fn from_roman(s: &str) -> Option<i64> {
    let (mut rest, mut n) = (s.to_uppercase(), 0);
    for (v, t) in ROMAN {
        let most = if t.len() > 1 || "VLD".contains(t) { 1 } else { 3 };
        for _ in 0..most {
            let Some(r) = rest.strip_prefix(t).map(str::to_string) else { break };
            (rest, n) = (r, n + v);
        }
    }
    let mut back = String::new();
    let mut m = n;
    for (v, t) in ROMAN {
        while m >= v {
            back.push_str(t);
            m -= v;
        }
    }
    (rest.is_empty() && n > 0 && back == s.to_uppercase()).then_some(n)
}
/// Is it a matrix, whose columns are looked at one by one?
fn columns(cx: &Cx, e: &Expr) -> Result<bool, Stop> {
    Ok(e.is_list() && e.at(0).is_some_and(|r| r.is_list() && r.len() > 0) && super::lists::dimensions(cx, e)?.len() == 2)
}
fn machine(e: &Expr) -> bool {
    matches!(e.node(), Node::Real(_))
}
fn range(cx: &mut Cx, a: &[Expr]) -> R {
    let one = Expr::from(1);
    let (lo, hi, d) = match a {
        [n] => (&one, n, &one),
        [a, b] => (a, b, &one),
        [a, b, d] => (a, b, d),
        _ => unreachable!("one to three arguments"),
    };
    let (Some(x), Some(y), Some(s)) = (exact(lo), exact(hi), exact(d)) else {
        // From a name on, as far as the difference is a number: Range[x, x + 2]
        if a.len() > 1 && a.iter().all(|e| !e.is_list() && !cx.is_open(e) || e.is_number() || e.bloom() != 0) && a.iter().any(|e| e.bloom() != 0) && a.iter().all(|e| e.as_str().is_none()) {
            let far = Expr::fn2(sym::TIMES, Expr::fn2(sym::PLUS, hi.clone(), Expr::fn2(sym::TIMES, Expr::from(-1), lo.clone())), Expr::fn2(sym::POWER, d.clone(), Expr::from(-1)));
            if let Some(q) = exact(&cx.value(&far)?) {
                if q.is_neg() {
                    return Ok(Out::Done(Expr::list(vec![])));
                }
                let n = q.floor().to_i64().filter(|n| *n < 1 << 30);
                let Some(n) = n else { return cx.refuse(Kind::Budget, "This range is too long") };
                cx.spend(16 * n as u64 + 16)?;
                let at = |k: i64| Expr::fn2(sym::PLUS, lo.clone(), Expr::fn2(sym::TIMES, Expr::from(k), d.clone()));
                return Ok(Out::Eval(Expr::list((0..=n).map(at).collect())));
            }
        }
        return Ok(Out::Same);
    };
    if s.is_zero() {
        return cx.refuse(Kind::Input, "A range needs a step that is not 0");
    }
    let inexact = machine(lo) || machine(d);
    let n = if inexact || machine(hi) {
        // The end counts as reached if only the last bits say otherwise.
        let q = (y.to_f64() - x.to_f64()) / s.to_f64();
        let r = q.round();
        if (q - r).abs() <= r.abs().max(1.0) * 0.5f64.powi(46) { r } else { q.floor() }
    } else {
        let q = cx.afford(cx.afford(y.try_add(&-&x))?.try_mul(&s.recip()))?;
        q.floor().to_f64()
    };
    if n < 0.0 {
        return Ok(Out::Done(Expr::list(vec![])));
    }
    let n = n.min(1e18) as u64 + 1;
    let _room = cx.reserve(n.saturating_mul(8))?;
    cx.spend(n)?;
    if inexact {
        let (x, s) = (x.to_f64(), s.to_f64());
        cx.machine();
        return Ok(Out::Done(Expr::reals((0..n).map(|k| x + k as f64 * s).collect())));
    }
    if let (Some(x), Some(s)) = (x.to_i64(), s.to_i64()) {
        if s.checked_mul(n as i64).and_then(|t| t.checked_add(x)).is_some() {
            return Ok(Out::Done(Expr::ints((0..n as i64).map(|k| x + k * s).collect())));
        }
    }
    let _room = cx.reserve(n.saturating_mul(64))?;
    let mut out = Vec::with_capacity(n as usize);
    let mut at = x;
    for _ in 0..n {
        cx.spend(8)?;
        out.push(Expr::rat(at.clone()));
        at = cx.afford(at.try_add(&s))?;
    }
    Ok(Out::Done(pack(out)))
}
/// How many elements there are; there has to be one. `None`: not known yet.
fn some(cx: &Cx, v: &Val, name: &str) -> Result<Option<i64>, Stop> {
    if v.expr().as_assoc().is_none() && !listed(cx, v.expr(), name)? {
        return Ok(None);
    }
    if v.len() == 0 {
        return cx.refuse(Kind::Undefined, format!("{name} of an empty list has no value"));
    }
    Ok(Some(v.len() as i64))
}
/// The sum of the elements, for the evaluator.
fn sum(cx: &mut Cx, v: &Val) -> Result<Expr, Stop> {
    cx.spend(4 * v.len() as u64)?;
    if v.prov().even() || v.prov().free() {
        if let Some(r) = added(cx, v.expr())? {
            return Ok(guard(r, v.prov().whole().firm()));
        }
    }
    let level = v.prov().level().firm();
    Ok(guard(Expr::of(sym::PLUS, v.els().map(|x| x.guarded()).collect()), level))
}
/// The sum of a block of numbers, or of the rows of one, unless it is too large for that.
fn added(cx: &mut Cx, e: &Expr) -> Result<Option<Expr>, Stop> {
    fn flat(e: &Expr) -> Option<&Data> {
        e.as_packed().filter(|p| p.shape().len() == 1).map(|p| p.data())
    }
    let r = match flat(e) {
        Some(Data::I64(d)) => return Ok(i64::try_from(d.iter().map(|x| *x as i128).sum::<i128>()).ok().map(Expr::from)),
        Some(Data::F64(d)) => vec![d.iter().sum::<f64>()],
        Some(_) => return Ok(None),
        None => {
            let Some(Data::F64(mut s)) = e.at(0).and_then(|r| flat(&r).cloned()) else { return Ok(None) };
            cx.spend(e.len() as u64 * s.len() as u64 / 4)?;
            for k in 1..e.len() {
                let r = e.at(k).expect("within the list");
                let Some(Data::F64(r)) = flat(&r).filter(|r| r.len() == s.len()) else { return Ok(None) };
                s.iter_mut().zip(r).for_each(|(s, x)| *s += x);
            }
            s
        }
    };
    if r.iter().any(|x| !x.is_finite()) {
        return Ok(None);
    }
    cx.machine();
    Ok(Some(if flat(e).is_some() { Expr::real(r[0]) } else { Expr::reals(r) }))
}
fn total(cx: &mut Cx, a: &[Val]) -> R {
    let v = &a[0];
    if !listy(cx, v.expr(), "Total")? {
        return Ok(Out::Same);
    }
    if v.expr().as_assoc().is_none() && !v.is_list() {
        return cx.refuse(Kind::Input, format!("Total needs a list, and {} is not one", v.expr().text(60).0));
    }
    let n = match a.get(1).map(|n| n.expr()) {
        None => 1,
        Some(e) if e.is(sym::INFINITY) => 64,
        Some(e) => match (e.as_i64(), e.args_if(sym::LIST)) {
            (Some(n), _) if n >= 1 => n.min(64),
            (_, Some([n])) if n.is_int(1) => 1,
            // The sums of the rows.
            (_, Some([n])) if n.is_int(2) => return Ok(Out::Eval(Expr::fn2(sym::MAP, Expr::symbol(sym::TOTAL), v.guarded()))),
            _ if e.bloom() != 0 => return Ok(Out::Same),
            _ => return cx.refuse(Kind::Unsupported, format!("{} does not say which levels to add up here", e.text(40).0)),
        },
    };
    if n > 1 && v.els().any(|x| x.is_list()) {
        let all = Expr::fn2(sym::TOTAL, Expr::call("Flatten", vec![v.guarded(), Expr::from(n - 1)]), Expr::from(1));
        return Ok(Out::Eval(all));
    }
    if v.len() == 0 {
        cx.owes(&v.firm());
        return Ok(Out::Done(Expr::from(0)));
    }
    Ok(Out::Eval(sum(cx, v)?))
}
/// The numbers of a list from the smallest to the largest.
pub(super) fn sorted(cx: &mut Cx, l: &Expr, name: &str) -> Result<Option<Vec<Expr>>, Stop> {
    let v = Val::plain(l.clone());
    if some(cx, &v, name)?.is_none() {
        return Ok(None);
    }
    let mut x: Vec<Expr> = v.els().map(|x| x.expr().clone()).collect();
    cx.spend(x.len() as u64 * (8 + 2 * x.len().max(2).ilog2() as u64))?;
    if x.iter().any(|x| exact(x).is_none()) {
        if x.iter().any(|x| x.bloom() != 0) {
            return Ok(None);
        }
        // Numbers such as Pi, one after the other into their places.
        let mut out: Vec<Expr> = vec![];
        for y in x {
            let (mut lo, mut hi) = (0, out.len());
            while lo < hi {
                let k = (lo + hi) / 2;
                cx.spend(16)?;
                match cx.decide(&Expr::fn2(sym::LESS, y.clone(), out[k].clone())) {
                    Some(true) => hi = k,
                    Some(false) => lo = k + 1,
                    None => return cx.refuse(Kind::Unsupported, format!("{name} needs real numbers in order, and {} could not be compared with {}", y.text(60).0, out[k].text(60).0)),
                }
            }
            out.insert(lo, y);
        }
        return Ok(Some(out));
    }
    if x.iter().any(machine) {
        cx.machine();
    }
    x.sort_by(|a, b| by_size(a, b).expect("numbers"));
    cx.spend(0)?;
    Ok(Some(x))
}
pub(super) fn beyond<T>(cx: &Cx, x: f64) -> Result<T, Stop> {
    if x.is_finite() { crate::arithmetic::arith::small(cx) } else { cx.refuse(Kind::Undefined, "The machine numbers here are too large") }
}
/// The variance of machine numbers in a unit that suits them, and this unit.
fn spread(cx: &mut Cx, x: &[Expr]) -> Result<Option<(f64, f64)>, Stop> {
    if !x.iter().any(machine) {
        return Ok(None);
    }
    Ok(away(cx, x)?.map(|(d, unit)| (d.iter().map(|x| x * x).sum::<f64>() / (d.len() as f64 - 1.0), unit)))
}
/// How far each number is from the average, in a unit that suits them, and this unit.
pub(super) fn away(cx: &mut Cx, x: &[Expr]) -> Result<Option<(Vec<f64>, f64)>, Stop> {
    let Some(e) = x.iter().map(exact).collect::<Option<Vec<Rat>>>() else { return Ok(None) };
    cx.machine();
    let y: Vec<f64> = e.iter().map(|r| r.to_f64()).collect();
    if let Some((_, y)) = e.iter().zip(&y).find(|(e, y)| !y.is_finite() || !e.is_zero() && !y.is_normal()) {
        return beyond(cx, *y);
    }
    // Seen from the first number, equal ones are exactly equal.
    let d: Vec<f64> = y.iter().map(|x| x - y[0]).collect();
    let most = d.iter().fold(0.0f64, |m, x| m.max(x.abs()));
    if most == 0.0 {
        return Ok(Some((d, 1.0)));
    }
    if !most.is_finite() {
        return beyond(cx, most);
    }
    let unit = 2f64.powi(most.log2().floor().clamp(-1000.0, 1000.0) as i32);
    let n = d.len() as f64;
    let m = d.iter().map(|x| x / unit).sum::<f64>() / n;
    Ok(Some((d.iter().map(|x| x / unit - m).collect(), unit)))
}
fn deviation(cx: &mut Cx, l: &Expr) -> R {
    if listed(cx, l, "StandardDeviation")? && l.len() > 1 {
        cx.spend(16 * l.len() as u64)?;
        let x: Vec<Expr> = Val::plain(l.clone()).els().map(|x| x.expr().clone()).collect();
        if let Some((v, unit)) = spread(cx, &x)? {
            let r = v.sqrt() * unit;
            return if v != 0.0 && !r.is_normal() { beyond(cx, r) } else { Ok(Out::Done(Expr::real(r))) };
        }
    }
    Ok(match variance(cx, l)? {
        Out::Done(v) | Out::Eval(v) => Out::Eval(Expr::fn1(sym::SQRT, v)),
        o => o,
    })
}
/// Are these real numbers, as far as anyone can say? Names in a short list are taken for real numbers, and the answer says so.
pub(super) fn all_real(cx: &mut Cx, x: &[Expr]) -> Result<bool, Stop> {
    for x in x {
        let p = Expr::fn2(sym::ELEMENT, x.clone(), Expr::symbol(sym::REALS));
        // What can be compared with 0 is a real number.
        if cx.decide(&p) != Some(true) && cx.decide(&Expr::fn2(sym::LESS, x.clone(), 0.into())).is_none() {
            // Nothing can be decided once the time is up.
            cx.spend(1)?;
            if x.bloom() == 0 || x.is_list() || cx.decide(&p) == Some(false) {
                return Ok(false);
            }
        }
        if x.bloom() != 0 {
            cx.need(p)?;
        }
    }
    Ok(true)
}
fn variance(cx: &mut Cx, l: &Expr) -> R {
    let v = Val::plain(l.clone());
    let Some(n) = some(cx, &v, "Variance")? else { return Ok(Out::Same) };
    if n < 2 {
        return cx.refuse(Kind::Undefined, "The variance needs at least two numbers");
    }
    cx.spend(16 * n as u64)?;
    let x: Vec<Expr> = v.els().map(|x| x.expr().clone()).collect();
    if let Some((v, unit)) = spread(cx, &x)? {
        // The unit is a power of 2, so nothing is lost but what is too small for any machine number.
        let r = v * unit * unit;
        return if v != 0.0 && !r.is_normal() { beyond(cx, r) } else { Ok(Out::Done(Expr::real(r))) };
    }
    let Some(y) = x.iter().map(|x| x.as_rat()).collect::<Option<Vec<Rat>>>() else {
        if !all_real(cx, &x)? {
            return if l.bloom() != 0 { Ok(Out::Same) } else { cx.refuse(Kind::Unsupported, "The variance needs real numbers here") };
        }
        let away = |x| Expr::fn2(sym::POWER, Expr::fn2(sym::PLUS, x, Expr::fn2(sym::TIMES, Expr::frac(-1, n), Expr::of(sym::PLUS, v.els().map(|x| x.expr().clone()).collect()))), 2.into());
        cx.spend(4 * n as u64 * n as u64)?;
        let sum = Expr::of(sym::PLUS, x.into_iter().map(away).collect());
        return Ok(Out::Eval(Expr::fn1(sym::EXPAND, Expr::fn2(sym::TIMES, Expr::frac(1, n - 1), sum))));
    };
    // Sum of squares minus the square of the sum over n.
    let (mut s, mut q) = (Rat::zero(), Rat::zero());
    for y in &y {
        s = cx.afford(s.try_add(y))?;
        q = cx.afford(y.try_mul(y).and_then(|t| q.try_add(&t)))?;
    }
    let m = cx.afford(s.try_mul(&s).and_then(|t| t.try_mul(&Rat::frac(-1, n))))?;
    Ok(Out::Done(Expr::rat(cx.afford(q.try_add(&m).and_then(|t| t.try_mul(&Rat::frac(1, n - 1))))?)))
}
fn accumulate(cx: &mut Cx, a: &[Val]) -> R {
    let v = &a[0];
    if v.expr().as_assoc().is_some() {
        let of = |f: &str| Expr::call(f, vec![v.guarded()]);
        return Ok(Out::Eval(Expr::call("AssociationThread", vec![of("Keys"), Expr::call("Accumulate", vec![of("Values")])])));
    }
    if !listed(cx, v.expr(), "Accumulate")? {
        return Ok(Out::Same);
    }
    cx.spend(2 * v.len() as u64)?;
    if let Some(Data::I64(d)) = v.expr().as_packed().filter(|p| p.shape().len() == 1 && !v.prov().has_parts()).map(|p| p.data()) {
        let mut s = 0i64;
        if let Some(r) = d.iter().map(|x| { s = s.checked_add(*x)?; Some(s) }).collect::<Option<Vec<i64>>>() {
            return value(cx, Val::new(Expr::ints(r), v.prov().clone()));
        }
    }
    if let Some(Data::F64(d)) = v.expr().as_packed().filter(|p| p.shape().len() == 1 && (v.prov().even() || v.prov().free())).map(|p| p.data()) {
        let r: Vec<f64> = d.iter().scan(0.0, |s, x| { *s += x; Some(*s) }).collect();
        if r.iter().all(|x| x.is_finite()) {
            cx.machine();
            cx.owes(&v.prov().whole());
            return Ok(Out::Done(Expr::reals(r)));
        }
    }
    Ok(Out::Eval(Expr::call("FoldList", vec![Expr::symbol(sym::PLUS), v.again()])))
}
fn neighbours(cx: &mut Cx, a: &[Val], name: &str, f: fn(Expr, Expr) -> Expr) -> R {
    let v = &a[0];
    if !listed(cx, v.expr(), name)? {
        return Ok(Out::Same);
    }
    let n = match a.get(1).map(|n| n.expr().as_i64()) {
        None => 1,
        Some(Some(n)) if n >= 0 => n,
        Some(None) if a[1].expr().bloom() != 0 => return Ok(Out::Same),
        _ => return cx.refuse(Kind::Unsupported, format!("{name} takes neighbours, once or several times")),
    };
    if n == 0 {
        return value(cx, v.clone());
    }
    cx.spend(8 * v.len() as u64)?;
    let x: Vec<Expr> = v.els().map(|x| x.guarded()).collect();
    let r = guard(Expr::list(x.windows(2).map(|w| f(w[0].clone(), w[1].clone())).collect()), v.prov().level());
    let again = n > 1 && v.len() > 1;
    Ok(Out::Eval(if again { Expr::call(name, vec![r, Expr::from(n - 1)]) } else { r }))
}
fn clip(cx: &mut Cx, a: &[Expr]) -> R {
    if a[0].is_list() {
        cx.spend(8 * a[0].len() as u64)?;
        return Ok(Out::Eval(Expr::list((0..a[0].len()).map(|k| Expr::call("Clip", std::iter::once(a[0].at(k).unwrap()).chain(a[1..].iter().cloned()).collect())).collect())));
    }
    let two = |e: Option<&Expr>, d: [Expr; 2]| match e {
        None => Some(d),
        Some(e) if e.is_list() && e.len() == 2 => Some([e.at(0).unwrap(), e.at(1).unwrap()]),
        _ => None,
    };
    let Some([lo, hi]) = two(a.get(1), [Expr::from(-1), Expr::from(1)]) else { return Ok(Out::Same) };
    let Some([under, over]) = two(a.get(2), [lo.clone(), hi.clone()]) else { return Ok(Out::Same) };
    let less = |cx: &mut Cx, x: &Expr, y: &Expr| by_size(x, y).map(|o| o.is_lt()).or_else(|| cx.decide(&Expr::fn2(sym::LESS, x.clone(), y.clone())));
    if [&a[0], &lo, &hi].iter().any(|x| machine(x)) {
        cx.machine();
    }
    if less(cx, &hi, &lo) == Some(true) {
        return cx.refuse(Kind::Input, "The lower limit is above the upper one");
    }
    Ok(match (less(cx, &a[0], &lo), less(cx, &hi, &a[0])) {
        (Some(true), _) => Out::Done(under),
        (_, Some(true)) => Out::Done(over),
        (Some(false), Some(false)) => Out::Done(a[0].clone()),
        _ => Out::Same,
    })
}
fn rescale(cx: &mut Cx, a: &[Expr]) -> R {
    if cx.is_open(&a[0]) && a.len() == 1 {
        return Ok(Out::Same);
    }
    let pair = |e: &Expr| if e.is_list() && e.len() == 2 { Some((e.at(0).unwrap(), e.at(1).unwrap())) } else { None };
    let (lo, hi) = match a.get(1) {
        Some(r) => match pair(r) {
            Some(r) => r,
            None => return Ok(Out::Same),
        },
        None => {
            if !listed(cx, &a[0], "Rescale")? {
                return Ok(Out::Same);
            }
            let Some(x) = sorted(cx, &a[0], "Rescale")? else { return Ok(Out::Same) };
            (x[0].clone(), x[x.len() - 1].clone())
        }
    };
    if lo == hi {
        return cx.refuse(Kind::Undefined, "All values are the same, so they cannot be spread over a range");
    }
    let Some((c, d)) = a.get(2).map_or(Some((Expr::from(0), Expr::from(1))), pair) else { return Ok(Out::Same) };
    let minus = |x: &Expr, y: &Expr| Expr::fn2(sym::PLUS, x.clone(), Expr::fn2(sym::TIMES, Expr::from(-1), y.clone()));
    // (x - a) (d - c) / (b - a) + c
    Ok(Out::Eval(Expr::fn2(sym::PLUS, c.clone(), Expr::of(sym::TIMES, vec![minus(&a[0], &lo), minus(&d, &c), Expr::fn2(sym::POWER, minus(&hi, &lo), Expr::from(-1))]))))
}
fn bins(cx: &mut Cx, a: &[Expr], lists: bool) -> R {
    let v = Val::plain(a[0].clone());
    if !listed(cx, &a[0], "Counting in bins")? {
        return Ok(Out::Same);
    }
    let x: Vec<Expr> = v.els().map(|x| x.expr().clone()).collect();
    let Some(y) = x.iter().map(exact).collect::<Option<Vec<Rat>>>() else {
        return if a[0].bloom() != 0 { Ok(Out::Same) } else { cx.refuse(Kind::Input, "Only numbers can be counted in bins") };
    };
    if x.iter().any(machine) || a.get(1).is_some_and(|b| b.flags() & quod_expr::flag::INEXACT != 0) {
        cx.machine();
    }
    let one = Expr::from(1);
    let spec = a.get(1).unwrap_or(&one);
    let nums = |e: &Expr| (0..e.len()).map(|k| exact(&e.at(k)?)).collect::<Option<Vec<Rat>>>();
    // {{b0, b1, ...}} are the limits themselves.
    let limits = if spec.is_list() && spec.len() == 1 && spec.at(0).unwrap().is_list() {
        nums(&spec.at(0).unwrap())
    } else {
        let r = if spec.is_list() {
            nums(spec).filter(|v| v.len() == 3)
        } else {
            exact(spec).filter(|d| !d.is_zero() && !d.is_neg()).map(|d| {
                let at = |r: Option<&Rat>, k: i64| r.map_or(Rat::zero(), |r| &Rat::from(&(r / &d).floor() + &Int::from(k)) * &d);
                vec![at(y.iter().min(), 0), if y.is_empty() { Rat::zero() } else { at(y.iter().max(), 1) }, d.clone()]
            })
        };
        match r {
            Some(r) if r[2].is_zero() || r[2].is_neg() || r[1] < r[0] => return cx.refuse(Kind::Input, "Bins need a beginning, a later end and a positive width"),
            Some(r) => {
                let n = (&(&r[1] - &r[0]) / &r[2]).floor().to_i64().unwrap_or(i64::MAX);
                cx.spend((n as u64).saturating_mul(8))?;
                let _room = cx.reserve((n as u64).saturating_mul(64))?;
                Some((0..=n).map(|k| &r[0] + &(&r[2] * &Rat::from(k))).collect())
            }
            None => None,
        }
    };
    let Some(limits) = limits else {
        return if spec.bloom() != 0 { Ok(Out::Same) } else { cx.refuse(Kind::Input, format!("{} does not describe bins", spec.text(60).0)) };
    };
    if !limits.is_sorted() {
        return cx.refuse(Kind::Input, "The limits of the bins must go upwards");
    }
    cx.spend(x.len() as u64 * (8 + 2 * limits.len().max(2).ilog2() as u64))?;
    let mut out = vec![vec![]; limits.len().saturating_sub(1)];
    for (x, y) in x.into_iter().zip(&y) {
        // The lower limit belongs to a bin and the upper one does not.
        let k = limits.partition_point(|b| b <= y);
        if k > 0 && k < limits.len() {
            out[k - 1].push(x);
        }
    }
    cx.spend(0)?;
    Ok(Out::Done(if lists { Expr::list(out.into_iter().map(pack).collect()) } else { Expr::ints(out.iter().map(|v| v.len() as i64).collect()) }))
}
fn nearest(cx: &mut Cx, a: &[Expr]) -> R {
    // `points -> labels` gives the labels.
    let (l, names) = match a[0].args_if(sym::RULE) {
        Some([l, n]) => (l, Some(n)),
        _ => (&a[0], None),
    };
    if !listed(cx, l, "Nearest")? {
        return Ok(Out::Same);
    }
    let point = |e: &Expr| if e.is_list() { (0..e.len()).map(|k| exact(&e.at(k)?)).collect::<Option<Vec<Rat>>>() } else { exact(e).map(|x| vec![x]) };
    let (Some(p), Some(x)) = ((0..l.len()).map(|k| point(&l.at(k).unwrap())).collect::<Option<Vec<_>>>(), point(&a[1])) else {
        return if l.bloom() != 0 || a[1].bloom() != 0 { Ok(Out::Same) } else { cx.refuse(Kind::Unsupported, "Nearest compares numbers and points made of numbers here") };
    };
    if p.is_empty() {
        return cx.refuse(Kind::Input, "There is nothing to choose from");
    }
    if p.iter().any(|p| p.len() != x.len()) || names.is_some_and(|n| n.is_list() && n.len() != p.len()) {
        return cx.refuse(Kind::Input, "The points do not have the same number of coordinates, or there are not as many labels");
    }
    if l.flags() & quod_expr::flag::INEXACT != 0 || a[1].flags() & quod_expr::flag::INEXACT != 0 {
        cx.machine();
    }
    let mut far = Vec::with_capacity(p.len());
    for p in &p {
        let mut s = Rat::zero();
        for (a, b) in p.iter().zip(&x) {
            let d = cx.afford(a.try_add(&-b))?;
            s = cx.afford(d.try_mul(&d).and_then(|q| s.try_add(&q)))?;
        }
        far.push(s);
    }
    cx.spend(16 * p.len() as u64)?;
    let mut at: Vec<usize> = (0..p.len()).collect();
    at.sort_by(|i, j| far[*i].cmp(&far[*j]));
    cx.spend(0)?;
    match a.get(2).map(|n| n.as_i64()) {
        None => at.truncate(at.partition_point(|k| far[*k] == far[at[0]])),
        Some(Some(n)) if n >= 0 => at.truncate(n as usize),
        _ => return Ok(Out::Same),
    }
    let label = |k: usize| match names {
        Some(n) if n.is_list() => n.at(k).unwrap(),
        Some(n) if n.is_sym("Automatic") => Expr::from(k as i64 + 1),
        _ => l.at(k).unwrap(),
    };
    Ok(Out::Done(pack(at.into_iter().map(label).collect())))
}

// ---------- digits ----------
/// The number without its sign, and the base. `None`: not known yet.
fn based(cx: &Cx, a: &[Expr]) -> Result<Option<(Int, Int)>, Stop> {
    let ten = Expr::from(10);
    let b = a.get(1).unwrap_or(&ten);
    match (a[0].as_int(), b.as_int()) {
        (_, Some(b)) if b.is_neg() || b.is_zero() || b.is_one() => cx.refuse(Kind::Input, format!("{b} cannot be the base of numbers")),
        (Some(n), Some(b)) => Ok(Some((n.abs(), b.clone()))),
        _ if a[0].bloom() != 0 || b.bloom() != 0 => Ok(None),
        _ => cx.refuse(Kind::Input, "Digits are for whole numbers"),
    }
}
/// The digits of `n`, which is not negative, from the highest on. Halving the number of digits keeps the divisions fast.
pub(crate) fn digits(cx: &Cx, n: &Int, b: &Int) -> Result<Vec<Int>, Stop> {
    let _room = cx.reserve(16 * (n.bits() as u64 / (b.bits() as u64 - 1).max(1) + 1))?;
    let mut powers = vec![b.clone()];
    while powers.last().unwrap() <= n {
        let p = powers.last().unwrap();
        let q = cx.afford(p.try_mul(p))?;
        powers.push(q);
    }
    // Parts of the number, each with 2^k digits.
    let mut parts = vec![n.clone()];
    for p in powers.iter().rev() {
        let mut next = Vec::with_capacity(2 * parts.len());
        for x in &parts {
            cx.spend(4)?;
            let (q, r) = if x < p { (Int::from(0), x.clone()) } else { cx.afford(x.try_divrem(p))? };
            if !(next.is_empty() && q.is_zero()) {
                next.push(q);
            }
            next.push(r);
        }
        parts = next;
    }
    Ok(parts)
}
fn undigits(cx: &Cx, d: Vec<Int>, b: &Int) -> Result<Int, Stop> {
    let (mut d, mut b) = (d, b.clone());
    while d.len() > 1 {
        cx.spend(d.len() as u64)?;
        let odd = d.len() % 2;
        let mut next = Vec::with_capacity(d.len() / 2 + 1);
        next.extend(d[..odd].iter().cloned());
        for p in d[odd..].chunks(2) {
            next.push(&cx.afford(p[0].try_mul(&b))? + &p[1]);
        }
        d = next;
        if d.len() > 1 {
            b = cx.afford(b.try_mul(&b))?;
        }
    }
    Ok(d.pop().unwrap_or(Int::from(0)))
}
fn from_digits(cx: &mut Cx, a: &[Expr]) -> R {
    let ten = Expr::from(10);
    let b = a.get(1).unwrap_or(&ten);
    if let Some(s) = a[0].as_str() {
        cx.spend(s.len() as u64)?;
        let Some(base) = b.as_i64().filter(|b| (2..=36).contains(b)) else { return cx.refuse(Kind::Input, "There are digits for the bases from 2 to 36") };
        if let Some(c) = s.chars().find(|c| !c.is_digit(base as u32)) {
            return cx.refuse(Kind::Input, format!("{c} is not a digit in base {base}"));
        }
        let d = s.chars().map(|c| Int::from(c.to_digit(base as u32).unwrap() as i64)).collect();
        return Ok(Out::Done(Expr::int(undigits(cx, d, &Int::from(base))?)));
    }
    if !listed(cx, &a[0], "FromDigits")? {
        return Ok(Out::Same);
    }
    let d: Vec<Expr> = (0..a[0].len()).map(|k| a[0].at(k).unwrap()).collect();
    cx.spend(8 * d.len() as u64)?;
    match (d.iter().map(|d| d.as_int().cloned()).collect::<Option<Vec<Int>>>(), b.as_int()) {
        (Some(d), Some(b)) => Ok(Out::Done(Expr::int(undigits(cx, d, b)?))),
        _ => {
            let n = d.len() as i64;
            Ok(Out::Eval(Expr::of(sym::PLUS, d.into_iter().zip(1..).map(|(d, k)| if k == n { d } else { Expr::fn2(sym::TIMES, d, Expr::fn2(sym::POWER, b.clone(), Expr::from(n - k))) }).collect())))
        }
    }
}
