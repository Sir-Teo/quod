//! The functions by name. Each gives as many values as it has; the caller takes as many as it wants.
use crate::algebra;
use crate::run::Run;
use crate::text;
use crate::value::*;
use quod_expr::Expr;

/// name, group, what it does, a small program
pub const NAMES: &str = include_str!("names.txt");
pub fn rows() -> impl Iterator<Item = [&'static str; 4]> {
    NAMES.lines().filter(|l| !l.is_empty()).map(|l| { let mut p = l.split('\t'); std::array::from_fn(|_| p.next().unwrap_or("")) })
}
pub fn is(n: &str) -> bool { rows().any(|r| r[0].split(' ').any(|x| x == n)) }
/// Every name that somebody can ask for, for the index.
pub fn known(f: &mut dyn FnMut(&str)) {
    rows().map(|r| r[0]).chain(MISSING.iter().map(|m| m.0)).flat_map(|n| n.split(' ')).for_each(f);
}
/// Names that people know and that are not here, with what to do.
pub fn missing(n: &str) -> Option<&'static str> {
    MISSING.iter().find(|m| m.0.split(' ').any(|x| x == n)).map(|m| m.1)
}
const MISSING: &[(&str, &str)] = &[
    ("load save fopen fclose fgetl fgets fread fwrite textscan csvread csvwrite dlmread dlmwrite readtable writetable importdata imread imwrite xlsread xlswrite dir mkdir delete fullfile fileparts pwd cd ls which mfilename addpath genpath rmpath run", "programs here cannot reach files. Write the values into the text"),
    ("i j complex conj imag angle fft ifft fft2 fftshift", "complex numbers are planned"),
    ("surf mesh contour contourf surfc meshc plot3 imagesc imshow colormap colorbar image quiver patch fill polar polarplot text annotation set get gca gcf line drawnow saveas print view shading animatedline area pie errorbar", "of the plots there are plot, scatter, bar, stem, histogram and those with logarithmic axes"),
    ("ode45 ode15s ode23 fminsearch fminunc fmincon fminbnd lsqcurvefit lsqnonlin fsolve optimset optimoptions linprog quadprog", "of these there are only fzero and integral"),
    ("input keyboard", "nobody can be asked while the program runs. Write the value into the program: n = 5"),
    ("syms sym solve diff_ simplify expand vpa subs", "ask Quod without a program: it calculates with letters by itself"),
    ("table containers datetime datestr datenum clock cputime now timer parpool regexp regexprep regexpi textread inputParser javaObject mex system inputname evalin assignin eval evalc uigetfile uicontrol", "it is planned or belongs to another program"),
];
/// Every place of `x` counts, also those that share letters: "aaa" has two of "aa", and both become `y`.
fn replaced(t: &str, x: &str, y: &str) -> String {
    let (mut out, mut from) = (String::new(), 0);
    for (k, _) in t.char_indices().filter(|(k, _)| t[*k..].starts_with(x)) {
        if k > from { out += &t[from..k] }
        out += y;
        from = k + x.len();
    }
    out + &t[from..]
}
/// What is left after one more sign that separates, if the text begins with one.
fn rest_after<'a>(t: &'a str, d: &V) -> Option<&'a str> {
    texts(d).ok()?.iter().filter(|d| !d.is_empty()).filter_map(|d| t.strip_prefix(&d[..])).min_by_key(|r| r.len())
}
fn arr(a: Arr) -> W<Vec<V>> { Ok(vec![V::Arr(a)]) }
fn num(x: f64) -> W<Vec<V>> { Ok(vec![V::num(x)]) }
fn yes(b: bool) -> W<Vec<V>> { Ok(vec![V::truth(b)]) }
fn string(t: &str) -> W<Vec<V>> { Ok(vec![V::text(t)]) }
fn truths(a: &Arr, f: impl Fn(f64) -> bool) -> W<Vec<V>> { arr(Arr { class: Class::Logical, two: false, ..a.map(|x| f(x) as u8 as f64) }) }
fn cell_row(v: Vec<V>) -> V { V::Cell(vec![!v.is_empty() as usize, v.len()], v) }
fn cell_col(v: Vec<V>) -> V { V::Cell(vec![v.len(), !v.is_empty() as usize], v) }

/// A part of an array or of a cell, which stays what it was.
pub fn part(v: &V, at: &[At]) -> W<V> {
    let d = v.dims();
    Ok(match v {
        V::Arr(a) => { let (p, s) = places(&d, at)?; V::Arr(Arr { two: a.two, ..Arr::new(a.class, s, p.iter().map(|i| a.v[*i]).collect()) }) }
        V::Cell(_, c) => { let (p, s) = places(&d, at)?; V::Cell(trim(s), p.iter().map(|i| c[*i].clone()).collect()) }
        V::Struct(_) => { places(&d, at)?; v.clone() }
        V::Fun(_) => return no("A function has no parts"),
    })
}
/// `[a, b]` and `[a; b]`, with cells and with texts in "two" quotes.
pub fn beside(k: usize, v: Vec<V>) -> W<V> {
    if v.len() == 1 { return v.into_iter().next().ok_or_else(String::new) }
    if v.iter().any(|x| matches!(x, V::Cell(..))) {
        let (mut d, mut out) = (vec![0, 0], vec![]);
        let mut places_ = vec![];
        for x in v {
            let (e, c) = match x { V::Cell(e, c) => (e, c), x => (vec![1, 1], vec![x]) };
            if c.is_empty() { continue }
            let base = out.len();
            places_.push(Arr::new(Class::Double, e, (base..base + c.len()).map(|i| i as f64).collect()));
            out.extend(c);
        }
        if !places_.is_empty() { let a = join(k, places_)?; d = a.dims.clone(); out = a.v.iter().map(|i| out[*i as usize].clone()).collect() }
        return Ok(V::Cell(d, out));
    }
    if v.iter().any(|x| matches!(x, V::Struct(_) | V::Fun(_))) { return no("Structures and functions stand beside each other only in a cell: {a, b}") }
    if v.iter().any(|x| matches!(x, V::Arr(a) if a.two)) { return no("Lists of texts in \"two\" quotes are not here yet. Put them into a cell: {'one', 'three'}") }
    Ok(V::Arr(join(k, v.into_iter().map(|x| if let V::Arr(a) = x { a } else { Arr::num(0.0) }).collect())?))
}
pub fn binary(r: &mut Run, o: &str, x: &V, y: &V) -> W<V> {
    // "a" + 5 joins texts in two quotes
    let two = |v: &V| matches!(v, V::Arr(a) if a.two);
    if two(x) || two(y) {
        let t = |v: &V| if v.is_text() { v.string() } else { text::number(v, None) };
        return match o {
            "+" => { let mut a = Arr::text(&(t(x)? + &t(y)?)); a.two = true; Ok(V::Arr(a)) }
            "==" | "~=" => Ok(V::truth((t(x)? == t(y)?) == (o == "=="))),
            _ => no("Texts in two quotes can only be joined with + and compared with == and ~="),
        };
    }
    if matches!((x, y), (V::Cell(..), _) | (_, V::Cell(..))) { return no(if matches!(o, "==" | "~=") { "Cells are compared with isequal, and texts in them with strcmp" } else { "Cells cannot be calculated with: take the values out with braces, c{1}" }) }
    let (a, b) = (x.arr()?, y.arr()?);
    r.spend(a.v.len().max(b.v.len()))?;
    let one = a.v.len() == 1 || b.v.len() == 1;
    Ok(V::Arr(match o {
        "*" if one => bin(".*", a, b)?,
        "/" if b.v.len() == 1 => bin("./", a, b)?,
        "\\" if a.v.len() == 1 => bin(".\\", a, b)?,
        "^" if a.v.len() == 1 && b.v.len() == 1 => bin(".^", a, b)?,
        "*" => {
            if a.dims.len() > 2 || b.dims.len() > 2 || a.cols() != b.rows() { return no(format!("The sizes {} and {} do not fit for *: as many columns on the left as rows on the right. Element by element it is .*", times(&a.dims), times(&b.dims))) }
            r.spend(a.rows().saturating_mul(a.cols()).saturating_mul(b.cols()))?;
            let c = joined(a.class, b.class)?;
            if matches!(c, Class::Int(..)) { return no("Matrices of whole-number classes cannot be multiplied: convert them with double") }
            let mut p = algebra::times(a, b);
            p.class = c;
            if c == Class::Single { p.v.iter_mut().for_each(|x| *x = c.keep(*x)) }
            p
        }
        "\\" => { r.spend(a.v.len().saturating_mul(a.cols() + b.cols()))?; algebra::divide(a, b, &mut |s| r.note(s))? }
        "/" => { r.spend(b.v.len().saturating_mul(a.rows() + b.rows()))?; algebra::divide(&b.turned(), &a.turned(), &mut |s| r.note(s))?.turned() }
        "^" => {
            if b.v.len() != 1 || b.v[0].fract() != 0.0 || b.v[0].abs() > 1e6 || a.rows() != a.cols() || a.dims.len() > 2 { return no("A power of a matrix needs a square matrix and a whole number. Element by element it is .^") }
            let mut n = b.v[0].abs() as u64;
            r.spend(a.v.len().saturating_mul(a.rows()).saturating_mul(40))?;
            let mut p = if b.v[0] < 0.0 { algebra::divide(a, &algebra::unit(a.rows()), &mut |s| r.note(s))? } else { a.clone().with(Class::Double) };
            let mut out = algebra::unit(a.rows());
            while n > 0 { if n & 1 == 1 { out = algebra::times(&out, &p) } p = algebra::times(&p, &p); n >>= 1 }
            out
        }
        o => bin(o, a, b)?,
    }))
}

/// Which dimension: the argument, or the first that is not one.
fn dim(a: &Arr, d: Option<&V>) -> W<usize> {
    match d { None => Ok(a.along()), Some(d) => match d.whole()? { 0 => no("Dimensions are counted from 1"), k => Ok(k - 1) } }
}
/// Every line of the array along `k` goes through `f`, which gives lines of one length.
fn fibres(a: &Arr, k: usize, mut f: impl FnMut(&[f64]) -> Vec<f64>) -> Arr {
    let d = folded(&a.dims, a.dims.len().max(k + 1));
    let (inner, n, outer): (usize, usize, usize) = (d[..k].iter().product(), d[k], d[k + 1..].iter().product());
    let mut lines = Vec::with_capacity(inner * outer);
    let mut l = vec![0.0; n];
    for o in 0..outer { for i in 0..inner { for (j, x) in l.iter_mut().enumerate() { *x = a.v[i + (j + o * n) * inner] } lines.push(f(&l)) } }
    let m = lines.first().map_or(1, Vec::len);
    let mut e = d;
    e[k] = m;
    let mut v = Vec::with_capacity(inner * m * outer);
    for o in 0..outer { for j in 0..m { for i in 0..inner { v.push(lines[i + o * inner][j]) } } }
    let c = if matches!(a.class, Class::Char | Class::Logical) { Class::Double } else { a.class };
    Arr::new(c, e, v)
}
/// The same to one number; a [] of 0x0 counts as one empty line.
fn reduce(a: &Arr, d: Option<&V>, f: impl Fn(&[f64]) -> f64) -> W<Arr> {
    let k = dim(a, d)?;
    let c = if matches!(a.class, Class::Char | Class::Logical) { Class::Double } else { a.class };
    if a.dims == [0, 0] && d.is_none() { return Ok(Arr { class: c, ..Arr::num(f(&[])) }) }
    let mut r = fibres(a, k, |l| vec![f(l)]);
    r.v.iter_mut().for_each(|x| *x = c.keep(*x));
    Ok(r)
}
fn total(l: &[f64]) -> f64 { l.iter().sum() }
fn mean(l: &[f64]) -> f64 { total(l) / l.len() as f64 }
fn variance(l: &[f64], whole: bool) -> f64 {
    if l.len() == 1 { return if l[0].is_finite() { 0.0 } else { f64::NAN } }
    let m = mean(l);
    l.iter().map(|x| (x - m) * (x - m)).sum::<f64>() / (l.len() as f64 - if whole { 0.0 } else { 1.0 })
}
fn order(x: &f64, y: &f64) -> std::cmp::Ordering { x.is_nan().cmp(&y.is_nan()).then(x.partial_cmp(y).unwrap_or(std::cmp::Ordering::Equal)) }
fn median(l: &[f64]) -> f64 {
    if l.is_empty() || l.iter().any(|x| x.is_nan()) { return f64::NAN }
    let mut v = l.to_vec();
    v.sort_by(order);
    let n = v.len();
    if n % 2 == 1 { v[n / 2] } else { (v[n / 2 - 1] + v[n / 2]) / 2.0 }
}
fn mode(l: &[f64]) -> f64 {
    let mut v = l.to_vec();
    v.sort_by(order);
    let (mut best, mut n) = (f64::NAN, 0);
    for g in v.chunk_by(|a, b| a == b) { if g.len() > n && !g[0].is_nan() { (best, n) = (g[0], g.len()) } }
    best
}
/// `zeros(2, 3)`, `zeros(3)`, `zeros([2 3])`, `zeros(size(a))`, with a class behind it.
fn shape(a: &[V]) -> W<(Vec<usize>, Class)> {
    let (mut d, mut c) = (vec![], Class::Double);
    let mut a = a;
    if let Some(k) = a.iter().position(V::is_text) {
        let n = a[k].string()?;
        c = if n == "like" { match a.get(k + 1) { Some(v) => v.arr()?.class, None => return no("like needs a value behind it") } } else { match Class::of(&n) { Some(c) => c, None => return no(format!("There is no class {n}")) } };
        a = &a[..k];
    }
    match a { [] => d = vec![1, 1], [one] => { let v = one.arr()?; if v.v.len() == 1 { let n = one.whole()?; d = vec![n, n] } else { for x in &v.v { d.push(V::num(*x).whole()?) } } } many => for x in many { d.push(x.whole()?) } }
    if d.len() < 2 { d = vec![d.first().copied().unwrap_or(0); 2] }
    match d.iter().try_fold(1usize, |n, k| n.checked_mul(*k)) { Some(n) if n <= crate::MOST => Ok((d, c)), _ => no(crate::BIG) }
}
fn filled(a: &[V], x: f64) -> W<Vec<V>> { let (d, c) = shape(a)?; let n = count(&d); arr(Arr::new(c, d, vec![x; n])) }
/// Texts of a cell, or the one text.
fn texts(v: &V) -> W<Vec<String>> { match v { V::Cell(_, c) => c.iter().map(V::string).collect(), o => Ok(vec![o.string()?]) } }
/// The same for a text and for each of a cell.
fn each_text(v: &V, f: &dyn Fn(&str) -> W<V>) -> W<Vec<V>> {
    Ok(vec![match v { V::Cell(d, c) => V::Cell(d.clone(), c.iter().map(|t| f(&t.string()?)).collect::<W<_>>()?), o => f(&o.string()?)? }])
}
fn retext(t: &str, like: &V) -> V { let mut a = Arr::text(t); a.two = matches!(like, V::Arr(b) if b.two); V::Arr(a) }
fn compare(a: &V, b: &V, f: &dyn Fn(&str, &str) -> bool) -> W<Vec<V>> {
    let hit = |x: &V, y: &V| x.is_text() && y.is_text() && matches!((x.string(), y.string()), (Ok(x), Ok(y)) if f(&x, &y));
    let list = |d: &[usize], v: Vec<bool>| arr(Arr::new(Class::Logical, d.to_vec(), v.into_iter().map(|b| b as u8 as f64).collect()));
    match (a, b) {
        (V::Cell(d, x), V::Cell(e, y)) => if d == e { list(d, x.iter().zip(y).map(|(x, y)| hit(x, y)).collect()) } else { no("Both cells need the same size") },
        (V::Cell(d, x), t) | (t, V::Cell(d, x)) => list(d, x.iter().map(|x| hit(x, t)).collect()),
        (x, y) => yes(hit(x, y)),
    }
}
fn to_number(t: &str) -> f64 {
    let t = t.trim().replace(',', "");
    match t.to_lowercase().trim_start_matches(['+', '-']) { "inf" => return if t.starts_with('-') { f64::NEG_INFINITY } else { f64::INFINITY }, "nan" | "" | "infinity" => return f64::NAN, _ => {} }
    if t.contains(|c: char| c.is_alphabetic() && !matches!(c, 'e' | 'E')) { f64::NAN } else { t.parse().unwrap_or(f64::NAN) }
}
/// Different values in order, where each came first and which it is.
fn unique(v: &[f64]) -> (Vec<f64>, Vec<usize>, Vec<usize>) {
    let mut o: Vec<usize> = (0..v.len()).collect();
    o.sort_by(|a, b| order(&v[*a], &v[*b]));
    let (mut u, mut first, mut which) = (vec![], vec![], vec![0; v.len()]);
    for i in o { if u.last() != Some(&v[i]) { u.push(v[i]); first.push(i) } which[i] = u.len() - 1 }
    (u, first, which)
}
fn need(a: &[V], n: usize, most: usize) -> W<()> {
    if a.len() < n { return no(format!("{n} value{} needed, and {} given", if n == 1 { " is" } else { "s are" }, match a.len() { 0 => "none is".into(), 1 => "one is".into(), k => format!("{k} are") })) }
    if a.len() > most { return no(format!("At most {most} value{} can be given here, and there are {}", if most == 1 { "" } else { "s" }, a.len())) }
    Ok(())
}
fn factorial(x: f64) -> f64 { (2..=x as u64).fold(1.0, |p, k| p * k as f64) }
fn gcd(a: f64, b: f64) -> f64 { let (mut a, mut b) = (a.abs(), b.abs()); while b > 0.0 { (a, b) = (b, a % b) } a }
fn is_prime(x: f64) -> bool { if x < 2.0 || x.fract() != 0.0 { return false } let mut k = 2.0; while k * k <= x { if x % k == 0.0 { return false } k += 1.0 } true }

pub fn call(r: &mut Run, n: &str, a: Vec<V>, want: usize) -> W<Vec<V>> {
    let a = &a[..];
    let math = |f: fn(f64) -> f64| -> W<Vec<V>> { need(a, 1, 1)?; let x = a[0].arr()?; let c = if matches!(x.class, Class::Char | Class::Logical) { Class::Double } else { x.class }; let mut y = x.map(|v| c.keep(f(v))); y.class = c; y.two = false; arr(y) };
    // Where a real number has no real answer
    let real = |f: fn(f64) -> f64, ok: fn(f64) -> bool| -> W<Vec<V>> { need(a, 1, 1)?; if a[0].arr()?.v.iter().any(|x| !ok(*x) && !x.is_nan()) { return no("The result is complex for one of these numbers, and complex numbers are not here yet") } math(f) };
    let two = |f: fn(f64, f64) -> f64| -> W<Vec<V>> { need(a, 2, 2)?; let (x, y) = (a[0].arr()?, a[1].arr()?); let c = joined(x.class, y.class)?; let mut z = each(x, y, |x, y| c.keep(f(x, y)))?; z.class = c; arr(z) };
    let operator = |r: &mut Run, o: &str| -> W<Vec<V>> { need(a, 2, 2)?; Ok(vec![binary(r, o, &a[0], &a[1])?]) };
    let whole = |v: &Arr| if v.v.iter().any(|x| x.fract() != 0.0 || *x < 0.0 || *x > 9007199254740992.0) { no("Whole numbers from 0 on are needed here") } else { Ok(()) };
    match n {
        // ---------- constants and new arrays ----------
        "zeros" => filled(a, 0.0), "ones" => filled(a, 1.0), "inf" | "Inf" => filled(a, f64::INFINITY), "nan" | "NaN" => filled(a, f64::NAN),
        "true" | "false" => { let (d, _) = shape(a)?; let c = count(&d); arr(Arr::new(Class::Logical, d, vec![(n == "true") as u8 as f64; c])) }
        "pi" => num(std::f64::consts::PI), "e" => no("There is no e: write exp(1)"),
        "eps" => { need(a, 0, 1)?; match a { [x] => { let x = x.scalar()?.abs(); num(if x == 0.0 { f64::from_bits(1) } else { f64::from_bits(x.to_bits() + 1) - x }) } _ => num(f64::EPSILON) } }
        "realmax" => num(f64::MAX), "realmin" => num(f64::MIN_POSITIVE),
        "intmax" | "intmin" => { let c = match a { [t] => t.string()?, _ => "int32".into() }; match Class::of(&c) { Some(Class::Int(64, _)) => no("Whole numbers of 64 bits are kept here only up to 9007199254740992"), Some(k @ Class::Int(..)) => arr(Arr::new(k, vec![1, 1], vec![if n == "intmax" { k.ends().1 } else { k.ends().0 }])), _ => no(format!("There is no class {c} of whole numbers")) } }
        "eye" => { let (d, c) = shape(a)?; let mut m = Arr::new(c, d.clone(), vec![0.0; count(&d)]); for i in 0..d[0].min(d[1]) { m.v[i + i * d[0]] = 1.0 } arr(m) }
        "rand" | "randn" => {
            let a = if a.first().is_some_and(V::is_text) { return no("The numbers here cannot be started with a seed of your own yet") } else { a };
            let (d, c) = shape(a)?;
            let g = r.dice()?;
            let v = (0..count(&d)).map(|_| if n == "rand" { g.unit() } else { let u = 1.0 - g.unit(); (-2.0 * u.ln()).sqrt() * (std::f64::consts::TAU * g.unit()).cos() }).collect();
            arr(Arr::new(c, d, v))
        }
        "randi" => {
            need(a, 1, 9)?;
            let l = a[0].arr()?;
            let (lo, hi) = match l.v[..] { [h] => (1.0, h), [l, h] => (l, h), _ => return no("The limits are one number or two") };
            if hi < lo || lo.fract() != 0.0 || hi.fract() != 0.0 || hi - lo > 1e15 { return no("The limits have to be whole numbers, the smaller one first") }
            let (d, c) = shape(&a[1..])?;
            let g = r.dice()?;
            arr(Arr::new(c, d.clone(), (0..count(&d)).map(|_| lo + g.below((hi - lo) as u64 + 1) as f64).collect()))
        }
        "randperm" => { need(a, 1, 2)?; let n = a[0].whole()?; let k = match a.get(1) { Some(k) => k.whole()?, None => n }; if k > n { return no("More numbers are wanted than there are") } if n > crate::MOST { return no(crate::BIG) } let g = r.dice()?; let mut v: Vec<f64> = (1..=n).map(|k| k as f64).collect(); for i in 0..k { let j = i + g.below((n - i) as u64) as usize; v.swap(i, j) } v.truncate(k); arr(Arr::row(v)) }
        "rng" => { r.note("rng is passed over: Quod starts its random numbers itself"); Ok(vec![]) }
        "linspace" | "logspace" => {
            need(a, 2, 3)?;
            let (x, y, k) = (a[0].scalar()?, a[1].scalar()?, match a.get(2) { Some(k) => k.whole()?.max(1), None => if n == "linspace" { 100 } else { 50 } });
            if k > crate::MOST { return no(crate::BIG) }
            let v = (0..k).map(|j| if j + 1 == k { y } else { x + (y - x) * j as f64 / (k - 1) as f64 });
            arr(Arr::row(if n == "linspace" { v.collect() } else { v.map(|p| 10f64.powf(p)).collect() }))
        }
        "colon" => { need(a, 2, 3)?; let v: Vec<f64> = a.iter().map(V::scalar).collect::<W<_>>()?; let (x, s, y) = if v.len() == 2 { (v[0], 1.0, v[1]) } else { (v[0], v[1], v[2]) }; if s == 0.0 || (y - x) * s < 0.0 { return arr(Arr::new(Class::Double, vec![1, 0], vec![])) } let k = ((y - x) / s + 1e-10).floor() as usize; if k > crate::MOST { return no(crate::BIG) } arr(Arr::row((0..=k).map(|k| x + k as f64 * s).collect())) }
        "repmat" => {
            need(a, 2, 9)?;
            let (d, _) = shape(&a[1..])?;
            let old = a[0].dims();
            let new: Vec<usize> = (0..d.len().max(old.len())).map(|k| old.get(k).unwrap_or(&1) * d.get(k).unwrap_or(&1)).collect();
            if new.iter().try_fold(1usize, |n, k| n.checked_mul(*k)).is_none_or(|n| n > crate::MOST) { return no(crate::BIG) }
            let at: Vec<At> = new.iter().enumerate().map(|(k, n)| { let m = *old.get(k).unwrap_or(&1); At::These((0..*n).map(|i| i % m.max(1)).collect(), vec![1, *n]) }).collect();
            Ok(vec![part(&a[0], &at)?])
        }
        "cat" => { need(a, 1, 99)?; let k = a[0].whole()?; if k == 0 || k > 6 { return no("The dimension is a whole number from 1 to 6") } if a.len() == 1 { return arr(Arr::new(Class::Double, vec![0, 0], vec![])) } Ok(vec![beside(k - 1, a[1..].to_vec())?]) }
        "horzcat" | "vertcat" => { need(a, 1, 99)?; Ok(vec![beside((n == "horzcat") as usize, a.to_vec())?]) }
        "diag" => {
            need(a, 1, 2)?;
            let x = a[0].arr()?;
            let k = match a.get(1) { Some(k) => k.scalar()? as i64, None => 0 };
            let (down, right) = ((-k).max(0) as usize, k.max(0) as usize);
            if x.is_vector() && !x.v.is_empty() {
                let m = x.v.len() + down + right;
                if m.checked_mul(m).is_none_or(|n| n > crate::MOST) { return no(crate::BIG) }
                let mut y = Arr::new(x.class, vec![m, m], vec![0.0; m * m]);
                for (i, v) in x.v.iter().enumerate() { y.v[i + down + (i + right) * m] = *v }
                return arr(y);
            }
            let l = x.rows().saturating_sub(down).min(x.cols().saturating_sub(right));
            arr(Arr { class: x.class, ..Arr::col((0..l).map(|i| x.at(i + down, i + right)).collect()) })
        }
        "meshgrid" | "ndgrid" => {
            need(a, 1, 2)?;
            let (x, y) = (a[0].arr()?, a.get(1).unwrap_or(&a[0]).arr()?);
            let (p, q) = (x.v.len(), y.v.len());
            if p.checked_mul(q).is_none_or(|n| n > crate::MOST) { return no(crate::BIG) }
            if n == "meshgrid" { Ok(vec![V::Arr(Arr::new(x.class, vec![q, p], (0..p * q).map(|k| x.v[k / q]).collect())), V::Arr(Arr::new(y.class, vec![q, p], (0..p * q).map(|k| y.v[k % q]).collect()))]) } else { Ok(vec![V::Arr(Arr::new(x.class, vec![p, q], (0..p * q).map(|k| x.v[k % p]).collect())), V::Arr(Arr::new(y.class, vec![p, q], (0..p * q).map(|k| y.v[k / p]).collect()))]) }
        }
        "magic" => { need(a, 1, 1)?; let n = a[0].whole()?; if n < 3 || n > 1000 { return no("A magic square here has from 3 to 1000 rows") } arr(algebra::magic(n)) }
        "kron" => { need(a, 2, 2)?; let (x, y) = (a[0].arr()?, a[1].arr()?); if x.v.len().checked_mul(y.v.len()).is_none_or(|n| n > crate::MOST) { return no(crate::BIG) } let d = vec![x.rows() * y.rows(), x.cols() * y.cols()]; arr(Arr::new(Class::Double, d.clone(), (0..count(&d)).map(|k| { let (i, j) = (k % d[0], k / d[0]); x.at(i / y.rows(), j / y.cols()) * y.at(i % y.rows(), j % y.cols()) }).collect())) }
        "tril" | "triu" => { need(a, 1, 2)?; let x = a[0].arr()?; let k = match a.get(1) { Some(k) => k.scalar()?, None => 0.0 }; let m = x.rows().max(1); let v = x.v.iter().enumerate().map(|(p, v)| { let d = (p / m) as f64 - (p % m) as f64; if n == "tril" && d <= k || n == "triu" && d >= k { *v } else { 0.0 } }).collect(); arr(Arr { v, ..x.clone() }) }

        // ---------- shape ----------
        "size" => {
            need(a, 1, 2)?;
            let d = a[0].dims();
            if let Some(k) = a.get(1) { return arr(Arr::row(k.arr()?.v.iter().map(|k| if *k < 1.0 { no("Dimensions are counted from 1") } else { Ok(*d.get(*k as usize - 1).unwrap_or(&1) as f64) }).collect::<W<_>>()?)) }
            if want < 2 { return arr(Arr::row(d.iter().map(|n| *n as f64).collect())) }
            Ok(folded(&d, want).into_iter().map(|n| V::num(n as f64)).collect())
        }
        "length" => { need(a, 1, 1)?; let d = a[0].dims(); num(if count(&d) == 0 { 0.0 } else { *d.iter().max().unwrap_or(&0) as f64 }) }
        "rows" | "columns" => { need(a, 1, 1)?; num(a[0].dims()[(n == "columns") as usize] as f64) }
        "numel" => { need(a, 1, 1)?; num(count(&a[0].dims()) as f64) }
        "ndims" => { need(a, 1, 1)?; num(a[0].dims().len() as f64) }
        "isempty" => { need(a, 1, 1)?; yes(a[0].is_empty()) }
        "isvector" | "isscalar" | "isrow" | "iscolumn" | "ismatrix" | "issquare" => { need(a, 1, 1)?; let d = a[0].dims(); let t = d.len() == 2; yes(t && match n { "isvector" => d[0] == 1 || d[1] == 1, "isscalar" => d == [1, 1], "isrow" => d[0] == 1, "iscolumn" => d[1] == 1, "issquare" => d[0] == d[1], _ => true }) }
        "reshape" => {
            need(a, 2, 9)?;
            let m = count(&a[0].dims());
            let mut d: Vec<Option<usize>> = if a.len() == 2 { a[1].arr()?.v.iter().map(|x| V::num(*x).whole().map(Some)).collect::<W<_>>()? } else { a[1..].iter().map(|x| if x.is_empty() { Ok(None) } else { x.whole().map(Some) }).collect::<W<_>>()? };
            if d.len() < 2 { return no("At least two sizes are needed") }
            if d.iter().filter(|x| x.is_none()).count() == 1 { let k: usize = d.iter().flatten().product(); if k == 0 || m % k != 0 { return no(format!("{m} values cannot be put into rows of {k}")) } d.iter_mut().for_each(|x| *x = x.or(Some(m / k))) }
            let d: Vec<usize> = d.into_iter().flatten().collect();
            if d.iter().try_fold(1usize, |n, k| n.checked_mul(*k)) != Some(m) { return no(format!("{m} values do not fill the size {}", times(&d))) }
            Ok(vec![match a[0].clone() { V::Arr(mut x) => { x.dims = trim(d); V::Arr(x) } V::Cell(_, c) => V::Cell(trim(d), c), o => o }])
        }
        "squeeze" => { need(a, 1, 1)?; let d = a[0].dims(); if d.len() == 2 { return Ok(a.to_vec()) } let e: Vec<usize> = d.into_iter().filter(|n| *n != 1).collect(); let mut x = a[0].arr()?.clone(); x.dims = trim(e); arr(x) }
        "permute" | "transpose" => {
            need(a, 1, 2)?;
            let x = a[0].arr()?;
            if n == "transpose" { return arr(x.turned()) }
            need(a, 2, 2)?;
            let p: Vec<usize> = a[1].arr()?.v.iter().map(|k| V::num(*k).whole()).collect::<W<_>>()?;
            let mut s = p.clone();
            s.sort_unstable();
            if s != (1..=p.len()).collect::<Vec<_>>() || p.len() < x.dims.len() { return no("The order has to name every dimension once, as in [2 1 3]") }
            let d = folded(&x.dims, p.len());
            let mut step = vec![1; p.len()];
            for k in 1..p.len() { step[k] = step[k - 1] * d[k - 1] }
            let e: Vec<usize> = p.iter().map(|k| d[k - 1]).collect();
            let v = (0..x.v.len()).map(|mut i| { let mut at = 0; for (k, m) in e.iter().enumerate() { at += i % m * step[p[k] - 1]; i /= m } x.v[at] }).collect();
            arr(Arr::new(x.class, e, v))
        }
        "find" => {
            need(a, 1, 3)?;
            let x = a[0].arr()?;
            let mut p: Vec<usize> = x.v.iter().enumerate().filter(|v| *v.1 != 0.0).map(|v| v.0).collect();
            if let Some(k) = a.get(1) { let k = k.whole()?; if matches!(a.get(2), Some(t) if t.string()? == "last") { let l = p.len(); p.drain(..l.saturating_sub(k)); } else { p.truncate(k) } }
            let row = x.dims.len() == 2 && x.dims[0] == 1 && x.dims[1] != 1;
            let give = |v: Vec<f64>| V::Arr(if row { Arr::row(v) } else if x.dims == [0, 0] { Arr::new(Class::Double, vec![0, 0], v) } else { Arr::col(v) });
            if want < 2 { return Ok(vec![give(p.iter().map(|k| *k as f64 + 1.0).collect())]) }
            let m = x.rows();
            Ok(vec![give(p.iter().map(|k| (k % m) as f64 + 1.0).collect()), give(p.iter().map(|k| (k / m) as f64 + 1.0).collect()), give(p.iter().map(|k| x.v[*k]).collect())])
        }
        "sort" => {
            need(a, 1, 3)?;
            let down = a.iter().skip(1).filter(|v| v.is_text()).map(V::string).collect::<W<Vec<_>>>()?.first().is_some_and(|t| t.eq_ignore_ascii_case("descend"));
            if let V::Cell(d, c) = &a[0] { let t = texts(&a[0])?; let mut o: Vec<usize> = (0..c.len()).collect(); o.sort_by(|x, y| t[*x].cmp(&t[*y])); return Ok(vec![V::Cell(d.clone(), o.iter().map(|k| c[*k].clone()).collect()), V::Arr(Arr::new(Class::Double, d.clone(), o.iter().map(|k| *k as f64 + 1.0).collect()))]) }
            let x = a[0].arr()?;
            let k = dim(x, a.iter().skip(1).find(|v| !v.is_text()))?;
            let by = |l: &[f64]| { let mut o: Vec<usize> = (0..l.len()).collect(); if down { o.sort_by(|a, b| order(&l[*b], &l[*a])) } else { o.sort_by(|a, b| order(&l[*a], &l[*b])) } o };
            let mut s = fibres(x, k, |l| by(l).iter().map(|k| l[*k]).collect());
            s.class = x.class;
            let mut p = fibres(x, k, |l| by(l).iter().map(|k| *k as f64 + 1.0).collect());
            p.class = Class::Double;
            Ok(vec![V::Arr(s), V::Arr(p)])
        }
        "sortrows" => {
            need(a, 1, 2)?;
            let x = a[0].arr()?;
            let by: Vec<f64> = match a.get(1) { Some(c) => c.arr()?.v.clone(), None => (1..=x.cols()).map(|k| k as f64).collect() };
            if by.iter().any(|k| *k == 0.0 || k.fract() != 0.0 || k.abs() > x.cols() as f64) { return no("There is no such column") }
            let mut o: Vec<usize> = (0..x.rows()).collect();
            o.sort_by(|p, q| by.iter().map(|c| { let j = c.abs() as usize - 1; let c1 = order(&x.at(*p, j), &x.at(*q, j)); if *c < 0.0 { c1.reverse() } else { c1 } }).find(|c| c.is_ne()).unwrap_or(std::cmp::Ordering::Equal));
            Ok(vec![part(&a[0], &[At::These(o.clone(), vec![1, o.len()]), At::All])?, V::Arr(Arr::col(o.iter().map(|k| *k as f64 + 1.0).collect()))])
        }
        "issorted" => { need(a, 1, 1)?; yes(a[0].arr()?.v.windows(2).all(|w| order(&w[0], &w[1]).is_le())) }
        "unique" => {
            need(a, 1, 2)?;
            if let V::Cell(d, _) = &a[0] { let mut t = texts(&a[0])?; t.sort(); t.dedup(); let v = t.iter().map(|t| V::text(t)).collect(); return Ok(vec![if d[0] == 1 && d[1] > 1 { cell_row(v) } else { cell_col(v) }]) }
            let x = a[0].arr()?;
            if let Some(o) = a.get(1) {
                if o.string()? != "rows" { return no("Of the options there is only 'rows'") }
                let mut o: Vec<Vec<f64>> = (0..x.rows()).map(|i| (0..x.cols()).map(|j| x.at(i, j)).collect()).collect();
                o.sort_by(|a, b| a.iter().zip(b).map(|(a, b)| order(a, b)).find(|c| c.is_ne()).unwrap_or(std::cmp::Ordering::Equal));
                o.dedup();
                let m = o.len();
                return arr(Arr::new(x.class, vec![m, x.cols()], (0..x.cols()).flat_map(|j| o.iter().map(move |r| r[j])).collect()));
            }
            let (u, f, w) = unique(&x.v);
            let row = x.dims.len() == 2 && x.dims[0] == 1 && x.dims[1] > 0;
            let mut out = if row { Arr::row(u) } else { Arr::col(u) };
            out.class = x.class;
            if x.dims == [0, 0] { out.dims = vec![0, 0] }
            Ok(vec![V::Arr(out), V::Arr(Arr::col(f.iter().map(|k| *k as f64 + 1.0).collect())), V::Arr(Arr::col(w.iter().map(|k| *k as f64 + 1.0).collect()))])
        }
        "union" | "intersect" | "setdiff" | "ismember" => {
            need(a, 2, 2)?;
            if a.iter().any(|v| matches!(v, V::Cell(..))) {
                let (x, y) = (texts(&a[0])?, texts(&a[1])?);
                if n == "ismember" { let v: Vec<f64> = x.iter().map(|t| y.contains(t) as u8 as f64).collect(); let d = if a[0].is_text() { vec![1, 1] } else { a[0].dims() }; return arr(Arr::new(Class::Logical, d, v)) }
                let mut t: Vec<String> = match n { "union" => x.into_iter().chain(y).collect(), "intersect" => x.into_iter().filter(|t| y.contains(t)).collect(), _ => x.into_iter().filter(|t| !y.contains(t)).collect() };
                t.sort();
                t.dedup();
                return Ok(vec![cell_row(t.iter().map(|t| V::text(t)).collect())]);
            }
            let (x, y) = (a[0].arr()?, a[1].arr()?);
            let mut other: Vec<(f64, usize)> = y.v.iter().copied().zip(0..).collect();
            other.sort_by(|a, b| order(&a.0, &b.0).then(a.1.cmp(&b.1)));
            let at = |v: f64| { let k = other.partition_point(|o| o.0 < v); other.get(k).filter(|o| o.0 == v).map(|o| o.1) };
            if n == "ismember" { return Ok(vec![V::Arr(Arr::new(Class::Logical, x.dims.clone(), x.v.iter().map(|v| at(*v).is_some() as u8 as f64).collect())), V::Arr(Arr::new(Class::Double, x.dims.clone(), x.v.iter().map(|v| at(*v).map_or(0.0, |k| k as f64 + 1.0)).collect()))]) }
            let v: Vec<f64> = match n { "union" => x.v.iter().chain(&y.v).copied().collect(), "intersect" => x.v.iter().copied().filter(|v| at(*v).is_some()).collect(), _ => x.v.iter().copied().filter(|v| at(*v).is_none()).collect() };
            let u = unique(&v).0;
            // Two columns give a column, everything else a row
            let column = |a: &Arr| a.dims[1] == 1 && a.dims[0] != 1;
            let col = if n == "setdiff" { !(x.dims[0] == 1) } else { column(x) && column(y) };
            let mut o = if col { Arr::col(u) } else { Arr::row(u) };
            o.class = x.class;
            arr(o)
        }
        "any" | "all" => { need(a, 1, 2)?; let x = a[0].arr()?; let all = n == "all"; let x = Arr { class: Class::Double, ..x.clone() }; let mut y = reduce(&x, a.get(1), |l| if all { l.iter().all(|x| *x != 0.0) } else { l.iter().any(|x| *x != 0.0 && !x.is_nan()) } as u8 as f64)?; y.class = Class::Logical; arr(y) }
        "nnz" => { need(a, 1, 1)?; num(a[0].arr()?.v.iter().filter(|x| **x != 0.0).count() as f64) }
        "fliplr" | "flipud" | "flip" | "circshift" | "rot90" => {
            need(a, 1, 3)?;
            let d = a[0].dims();
            if n == "rot90" { need(a, 1, 2)?; let k = match a.get(1) { Some(k) => k.scalar()?.rem_euclid(4.0) as usize, None => 1 }; let mut x = a[0].arr()?.clone(); for _ in 0..k { let t = x.turned(); let (p, _) = places(&t.dims, &[At::These((0..t.rows()).rev().collect(), vec![1, t.rows()]), At::All])?; x = Arr { v: p.iter().map(|i| t.v[*i]).collect(), ..t } } return arr(x) }
            let first = d.iter().position(|n| *n != 1).unwrap_or(0);
            let (k, by) = match n { "fliplr" => (1, 0), "flipud" => (0, 0), "flip" => (match a.get(1) { Some(k) => k.whole()?.max(1) - 1, None => first }, 0), _ => { need(a, 2, 3)?; let s = a[1].arr()?; if s.v.len() != 1 { return no("One step, and behind it the dimension: circshift(a, 1, 2)") } (match a.get(2) { Some(k) => k.whole()?.max(1) - 1, None => first }, s.v[0] as i64) } };
            let m = *d.get(k).unwrap_or(&1);
            let at: Vec<At> = (0..d.len().max(k + 1)).map(|j| if j != k { At::All } else { At::These((0..m).map(|i| if n == "circshift" { (i as i64 - by).rem_euclid(m.max(1) as i64) as usize } else { m - 1 - i }).collect(), vec![1, m]) }).collect();
            Ok(vec![part(&a[0], &at)?])
        }
        "sub2ind" => { need(a, 3, 9)?; let d: Vec<usize> = a[0].arr()?.v.iter().map(|x| *x as usize).collect(); let mut out = a[1].arr()?.map(|_| 1.0); let mut s = 1.0; for (k, x) in a[1..].iter().enumerate() { let x = x.arr()?; if x.v.len() != out.v.len() { return no("All places need the same size") } let m = *d.get(k).unwrap_or(&1) as f64; if x.v.iter().any(|x| *x < 1.0 || *x > m) { return no("One of the places is outside the array") } for (o, x) in out.v.iter_mut().zip(&x.v) { *o += (x - 1.0) * s } s *= m } arr(out) }
        "ind2sub" => { need(a, 2, 2)?; let d: Vec<usize> = a[0].arr()?.v.iter().map(|x| *x as usize).collect(); let x = a[1].arr()?; if x.v.iter().any(|x| *x < 1.0 || *x > count(&d) as f64) { return no("One of the places is outside the array") } let d = folded(&d, want.max(1)); let mut s = 1; Ok(d.iter().map(|m| { let r = V::Arr(x.map(|x| ((x as usize - 1) / s % m) as f64 + 1.0)); s *= m; r }).collect()) }
        "accumarray" => { need(a, 2, 2)?; let (p, v) = (a[0].arr()?, a[1].arr()?); if p.cols() != 1 { return no("Only one column of places is here yet") } whole(p)?; let m = p.v.iter().fold(0.0f64, |m, x| m.max(*x)) as usize; if m > crate::MOST { return no(crate::BIG) } if v.v.len() != 1 && v.v.len() != p.v.len() { return no("As many values as places are needed") } let mut o = vec![0.0; m]; for (k, i) in p.v.iter().enumerate() { if *i < 1.0 { return no("Places are counted from 1") } o[*i as usize - 1] += v.v[if v.v.len() == 1 { 0 } else { k }] } arr(Arr::col(o)) }

        // ---------- calculating ----------
        "plus" => operator(r, "+"), "minus" => operator(r, "-"), "times" => operator(r, ".*"), "mtimes" => operator(r, "*"), "rdivide" => operator(r, "./"), "power" => operator(r, ".^"), "mpower" => operator(r, "^"), "mldivide" => operator(r, "\\"), "mrdivide" => operator(r, "/"),
        "eq" => operator(r, "=="), "ne" => operator(r, "~="), "lt" => operator(r, "<"), "gt" => operator(r, ">"), "le" => operator(r, "<="), "ge" => operator(r, ">="), "and" => operator(r, "&"), "or" => operator(r, "|"),
        "not" => { need(a, 1, 1)?; truths(a[0].arr()?, |x| x == 0.0) }
        "xor" => { need(a, 2, 2)?; let mut z = each(a[0].arr()?, a[1].arr()?, |x, y| ((x != 0.0) != (y != 0.0)) as u8 as f64)?; z.class = Class::Logical; arr(z) }
        "uminus" => math(|x| -x),
        "sqrt" => real(f64::sqrt, |x| x >= 0.0), "log" => real(f64::ln, |x| x >= 0.0), "log2" => real(f64::log2, |x| x >= 0.0), "log10" => real(f64::log10, |x| x >= 0.0), "log1p" => real(f64::ln_1p, |x| x >= -1.0),
        "asin" => real(f64::asin, |x| x.abs() <= 1.0), "acos" => real(f64::acos, |x| x.abs() <= 1.0), "acosh" => real(f64::acosh, |x| x >= 1.0), "atanh" => real(f64::atanh, |x| x.abs() <= 1.0),
        "exp" => math(f64::exp), "expm1" => math(f64::exp_m1), "abs" => math(f64::abs), "floor" => math(f64::floor), "ceil" => math(f64::ceil), "fix" => math(f64::trunc), "sign" => math(|x| if x > 0.0 { 1.0 } else if x < 0.0 { -1.0 } else { x }),
        "sin" => math(f64::sin), "cos" => math(f64::cos), "tan" => math(f64::tan), "atan" => math(f64::atan), "sinh" => math(f64::sinh), "cosh" => math(f64::cosh), "tanh" => math(f64::tanh), "asinh" => math(f64::asinh), "sec" => math(|x| 1.0 / x.cos()), "csc" => math(|x| 1.0 / x.sin()), "cot" => math(|x| 1.0 / x.tan()),
        "deg2rad" => math(f64::to_radians), "rad2deg" => math(f64::to_degrees),
        // At the angles where school books have whole numbers these have them too
        "sind" => math(|x| { let y = x % 360.0; if y % 180.0 == 0.0 { 0.0 } else if y % 90.0 == 0.0 { if y == 90.0 || y == -270.0 { 1.0 } else { -1.0 } } else if y % 30.0 == 0.0 { y.to_radians().sin().signum() * if y % 60.0 == 0.0 { 0.75f64.sqrt() } else { 0.5 } } else { y.to_radians().sin() } }),
        "cosd" => math(|x| { let y = (x % 360.0).abs(); if y % 180.0 == 90.0 { 0.0 } else if y % 180.0 == 0.0 { if y == 180.0 { -1.0 } else { 1.0 } } else if y % 60.0 == 0.0 { y.to_radians().cos().signum() * 0.5 } else { y.to_radians().cos() } }),
        "tand" => math(|x| { let y = x % 180.0; if y == 0.0 { 0.0 } else if y.abs() == 90.0 { y.signum() * f64::INFINITY } else if y.abs() == 45.0 { y.signum() } else if y.abs() == 135.0 { -y.signum() } else { y.to_radians().tan() } }),
        "real" => math(|x| x),
        "round" => { need(a, 1, 2)?; match a.get(1) { None => math(round), Some(d) => { let d = d.scalar()?; let k = 10f64.powf(d.trunc()); let x = a[0].arr()?; arr(x.map(|v| { let w = round(v * k) / k; if w.is_finite() { w } else { v } })) } } }
        "mod" => two(modulo), "rem" => two(|x, y| if y == 0.0 { f64::NAN } else { rest(x, y) }), "atan2" => two(f64::atan2), "hypot" => two(f64::hypot),
        "idivide" => {
            need(a, 2, 3)?;
            let (x, y) = (a[0].arr()?, a[1].arr()?);
            let c = joined(x.class, y.class)?;
            if !matches!(c, Class::Int(..)) { return no("One of the two has to be of a whole-number class, such as int32(7)") }
            let f: fn(f64) -> f64 = match a.get(2).map(V::string).transpose()?.as_deref() { None | Some("fix") => f64::trunc, Some("floor") => f64::floor, Some("ceil") => f64::ceil, Some("round") => round, _ => return no("The last word is 'fix', 'floor', 'ceil' or 'round'") };
            let mut z = each(x, y, |x, y| c.keep(f(x / y)))?;
            z.class = c;
            arr(z)
        }
        "gcd" | "lcm" => { need(a, 2, 2)?; whole(&a[0].arr()?.map(f64::abs))?; whole(&a[1].arr()?.map(f64::abs))?; if n == "gcd" { two(gcd) } else { two(|x, y| if x == 0.0 || y == 0.0 { 0.0 } else { (x / gcd(x, y) * y).abs() }) } }
        "bitand" | "bitor" | "bitxor" | "bitshift" => { need(a, 2, 2)?; whole(a[0].arr()?)?; match n { "bitshift" => two(|x, k| if k >= 0.0 { x * 2f64.powf(k) } else { (x / 2f64.powf(-k)).floor() }), _ => { whole(a[1].arr()?)?; match n { "bitand" => two(|x, y| (x as u64 & y as u64) as f64), "bitor" => two(|x, y| (x as u64 | y as u64) as f64), _ => two(|x, y| (x as u64 ^ y as u64) as f64) } } } }
        "nthroot" => { need(a, 2, 2)?; let (x, k) = (a[0].arr()?, a[1].scalar()?); if k % 2.0 == 0.0 && x.v.iter().any(|x| *x < 0.0) { return no("An even root of a negative number is not real") } arr(x.map(|x| { let y = x.abs().powf(1.0 / k); let z = y.round(); let y = if z.powf(k) == x.abs() { z } else { y }; if x < 0.0 { -y } else { y } })) }
        "factorial" => { need(a, 1, 1)?; whole(a[0].arr()?)?; math(|x| if x > 170.0 { f64::INFINITY } else { factorial(x) }) }
        "nchoosek" => {
            need(a, 2, 2)?;
            let (x, k) = (a[0].arr()?, a[1].whole()?);
            if x.v.len() == 1 { whole(x)?; let m = x.v[0]; if k as f64 > m { return no("The second number is larger than the first") } let k = (k as f64).min(m - k as f64); let mut p = 1.0; let mut j = 1.0; while j <= k { p = (p * (m - k + j) / j).round(); j += 1.0; r.spend(1)? } if p > 9e15 { r.note("The number is larger than 2^53, so its last digits are not exact") } return num(p) }
            let m = x.v.len();
            let mut rows: Vec<Vec<usize>> = vec![];
            let mut c: Vec<usize> = (0..k).collect();
            if k <= m { loop { r.spend(k)?; rows.push(c.clone()); if rows.len() * k.max(1) > crate::MOST { return no(crate::BIG) } let Some(i) = (0..k).rev().find(|i| c[*i] < m - k + i) else { break }; c[i] += 1; for j in i + 1..k { c[j] = c[j - 1] + 1 } } }
            arr(Arr::new(x.class, vec![rows.len(), k], (0..k).flat_map(|j| rows.iter().map(move |r| r[j])).map(|i| x.v[i]).collect()))
        }
        "primes" => { need(a, 1, 1)?; let m = a[0].scalar()?.max(0.0).min(1e10) as usize; if m > 5_000_000 { return no("Primes are listed here up to 5,000,000") } r.spend(m)?; let mut s = vec![true; m + 1]; let mut v = vec![]; for i in 2..=m { if s[i] { v.push(i as f64); let mut j = i.saturating_mul(i); while j <= m { s[j] = false; j += i } } } arr(Arr::row(v)) }
        "isprime" => { need(a, 1, 1)?; let x = a[0].arr()?; if x.v.iter().any(|x| *x > 1e12) { return no("Up to 10^12 here. Ask Quod without a program for larger ones") } for v in &x.v { r.spend(v.max(0.0).sqrt() as usize)? } truths(x, is_prime) }
        "factor" => { need(a, 1, 1)?; let mut x = a[0].scalar()?; if x < 1.0 || x.fract() != 0.0 || x > 1e12 { return no("A whole number from 1 to 10^12 is needed") } r.spend(x.sqrt() as usize)?; let mut v = vec![]; let mut k = 2.0; while k * k <= x { while x % k == 0.0 { v.push(k); x /= k } k += 1.0 } if x > 1.0 || v.is_empty() { v.push(x) } arr(Arr::row(v)) }
        "isnan" => { need(a, 1, 1)?; truths(a[0].arr()?, f64::is_nan) } "isinf" => { need(a, 1, 1)?; truths(a[0].arr()?, f64::is_infinite) } "isfinite" => { need(a, 1, 1)?; truths(a[0].arr()?, f64::is_finite) }
        "sum" => { need(a, 1, 2)?; if a.get(1).is_some_and(|t| t.is_text() && t.string().is_ok_and(|t| t == "all")) { return num(total(&a[0].arr()?.v)) } arr(reduce(a[0].arr()?, a.get(1), total)?) }
        "prod" => { need(a, 1, 2)?; arr(reduce(a[0].arr()?, a.get(1), |l| l.iter().product())?) }
        "max" | "min" => {
            need(a, 1, 3)?;
            let big = n == "max";
            // NaN is passed over as long as there is anything else
            let pick = move |x: f64, y: f64| if x.is_nan() { y } else if y.is_nan() || (if big { x >= y } else { x <= y }) { x } else { y };
            let x = a[0].arr()?;
            if a.len() >= 2 && !a[1].is_empty() { need(a, 2, 2)?; let y = a[1].arr()?; let c = joined(x.class, y.class)?; let mut z = each(x, y, |x, y| c.keep(pick(x, y)))?; z.class = c; return arr(z) }
            if x.v.is_empty() { return Ok(vec![V::Arr(Arr::new(Class::Double, vec![0, 0], vec![])), V::Arr(Arr::new(Class::Double, vec![0, 0], vec![]))]) }
            let x = if a.get(2).is_some_and(V::is_text) { &Arr { class: x.class, ..Arr::col(x.v.clone()) } } else { x };
            let k = dim(x, a.get(2).filter(|t| !t.is_text()))?;
            let best = |l: &[f64]| l.iter().enumerate().fold(0, |b, (k, v)| if l[b].is_nan() && !v.is_nan() || (if big { *v > l[b] } else { *v < l[b] }) { k } else { b });
            let m = fibres(x, k, |l| vec![l[best(l)]]);
            let mut p = fibres(x, k, |l| vec![best(l) as f64 + 1.0]);
            p.class = Class::Double;
            Ok(vec![V::Arr(m), V::Arr(p)])
        }
        "cumsum" | "cumprod" | "cummax" | "cummin" => { need(a, 1, 2)?; let x = a[0].arr()?; let k = dim(x, a.get(1))?; let mut y = fibres(x, k, |l| l.iter().scan(None, |s: &mut Option<f64>, x| { let v = match *s { None => *x, Some(s) => match n { "cumsum" => s + x, "cumprod" => s * x, "cummax" => if x.is_nan() || s >= *x { s } else { *x }, _ => if x.is_nan() || s <= *x { s } else { *x } } }; *s = Some(v); Some(v) }).collect()); let c = y.class; y.v.iter_mut().for_each(|x| *x = c.keep(*x)); arr(y) }
        "diff" => { need(a, 1, 3)?; let mut x = a[0].arr()?.clone(); if matches!(x.class, Class::Logical | Class::Char) { x.class = Class::Double } let c = x.class; for _ in 0..match a.get(1) { Some(k) if !k.is_empty() => k.whole()?, _ => 1 } { let k = dim(&x, a.get(2))?; if *x.dims.get(k).unwrap_or(&1) < 2 { return arr(Arr::new(c, vec![0, 0], vec![])) } x = fibres(&x, k, |l| l.windows(2).map(|w| c.keep(w[1] - w[0])).collect()) } arr(x) }

        // ---------- statistics ----------
        "mean" | "median" | "mode" | "range" => {
            need(a, 1, 2)?;
            let x = a[0].arr()?;
            let x = Arr { class: if matches!(x.class, Class::Single) { x.class } else { Class::Double }, ..x.clone() };
            let x = if a.get(1).is_some_and(V::is_text) { if a[1].string()? != "all" { return no("Of the options there is only 'all'") } Arr::col(x.v) } else { x };
            if x.v.is_empty() && n == "range" { return no("There are no values") }
            arr(reduce(&x, a.get(1).filter(|t| !t.is_text()), match n { "mean" => mean, "median" => median, "mode" => mode, _ => |l: &[f64]| l.iter().fold(f64::MIN, |m, x| m.max(*x)) - l.iter().fold(f64::MAX, |m, x| m.min(*x)) })?)
        }
        "std" | "var" => { need(a, 1, 3)?; let x = Arr { class: Class::Double, ..a[0].arr()?.clone() }; let w = match a.get(1) { Some(w) if !w.is_empty() => match w.scalar()? { 0.0 => false, 1.0 => true, _ => return no("The second value is 0 (divide by n - 1) or 1 (divide by n)") }, _ => false }; if x.v.is_empty() { return num(f64::NAN) } let root = n == "std"; arr(reduce(&x, a.get(2), |l| { let v = variance(l, w); if root { v.sqrt() } else { v } })?) }
        "cov" | "corrcoef" => {
            need(a, 1, 2)?;
            let x = a[0].arr()?;
            let c: Vec<Vec<f64>> = match a.get(1) { Some(y) => vec![x.v.clone(), y.arr()?.v.clone()], None if x.is_vector() => vec![x.v.clone()], None => (0..x.cols()).map(|j| x.v[j * x.rows()..(j + 1) * x.rows()].to_vec()).collect() };
            if c.iter().any(|v| v.len() != c[0].len() || v.len() < 2) { return no("Both need the same number of values, and at least two") }
            let m: Vec<f64> = c.iter().map(|v| mean(v)).collect();
            let s = |i: usize, j: usize| c[i].iter().zip(&c[j]).map(|(x, y)| (x - m[i]) * (y - m[j])).sum::<f64>() / (c[0].len() - 1) as f64;
            let k = c.len();
            arr(Arr::new(Class::Double, vec![k, k], (0..k * k).map(|p| { let (i, j) = (p % k, p / k); if n == "cov" { s(i, j) } else if i == j { 1.0 } else { s(i, j) / (s(i, i) * s(j, j)).sqrt() } }).collect()))
        }
        "histcounts" => { need(a, 2, 2)?; let (x, e) = (a[0].arr()?, a[1].arr()?); if e.v.len() < 2 || e.v.windows(2).any(|w| w[1] <= w[0]) { return no("The edges have to be at least two numbers that grow: histcounts(x, 0:10:100)") } let m = e.v.len() - 1; r.spend(x.v.len().saturating_mul(m))?; let mut c = vec![0.0; m]; for v in &x.v { if let Some(k) = (0..m).find(|k| *v >= e.v[*k] && (*v < e.v[k + 1] || *k == m - 1 && *v == e.v[m])) { c[k] += 1.0 } } Ok(vec![V::Arr(Arr::row(c)), a[1].clone()]) }

        // ---------- matrices ----------
        "det" | "inv" | "rank" | "trace" | "eig" | "chol" | "qr" | "lu" | "pinv" | "cond" | "svd" | "null" | "expm" => { need(a, 1, 2)?; let x = a[0].arr()?; if x.dims.len() > 2 { return no("A matrix is needed here") } r.spend(x.v.len().saturating_mul(x.rows().max(x.cols())).saturating_mul(12))?; let mut notes = vec![]; let v = algebra::call(n, x, want, &mut |s| notes.push(s))?; notes.into_iter().for_each(|s| r.note(s)); Ok(v.into_iter().map(V::Arr).collect()) }
        "norm" => {
            need(a, 1, 2)?;
            let x = a[0].arr()?;
            let p = match a.get(1) { None => 2.0, Some(t) if t.is_text() => match &*t.string()?.to_lowercase() { "fro" => 0.0, "inf" => f64::INFINITY, _ => return no("The kind is 1, 2, Inf or 'fro'") }, Some(p) => p.scalar()? };
            let s = |v: &[f64]| v.iter().map(|x| x.abs()).sum::<f64>();
            if p == 0.0 || x.is_vector() && p == 2.0 { let m = x.v.iter().fold(0.0f64, |m, x| m.max(x.abs())); return num(if m == 0.0 || !m.is_finite() { m } else { m * x.v.iter().map(|x| (x / m).powi(2)).sum::<f64>().sqrt() }) }
            if x.is_vector() { return num(if p == 1.0 { s(&x.v) } else if p == f64::INFINITY { x.v.iter().fold(0.0, |m, x| m.max(x.abs())) } else if p == f64::NEG_INFINITY { x.v.iter().fold(f64::INFINITY, |m, x| m.min(x.abs())) } else { x.v.iter().map(|x| x.abs().powf(p)).sum::<f64>().powf(1.0 / p) }) }
            if p == 2.0 { r.spend(x.v.len().saturating_mul(x.cols()).saturating_mul(12))?; return num(algebra::singular(x)?.first().copied().unwrap_or(0.0)) }
            let y = if p == 1.0 { x.clone() } else if p == f64::INFINITY { x.turned() } else { return no("For a matrix the kind is 1, 2, Inf or 'fro'") };
            num((0..y.cols()).map(|j| s(&y.v[j * y.rows()..(j + 1) * y.rows()])).fold(0.0, f64::max))
        }
        "dot" => { need(a, 2, 2)?; let (x, y) = (a[0].arr()?, a[1].arr()?); if x.v.len() != y.v.len() { return no("Both need the same number of values") } if x.is_vector() && y.is_vector() { return num(x.v.iter().zip(&y.v).map(|(x, y)| x * y).sum()) } arr(reduce(&bin(".*", x, y)?, None, total)?) }
        "cross" => { need(a, 2, 2)?; let (x, y) = (a[0].arr()?, a[1].arr()?); let ([a1, a2, a3], [b1, b2, b3]) = (&x.v[..], &y.v[..]) else { return no("Both need three values") }; arr(Arr::new(Class::Double, x.dims.clone(), vec![a2 * b3 - a3 * b2, a3 * b1 - a1 * b3, a1 * b2 - a2 * b1])) }

        // ---------- polynomials and curves ----------
        "polyval" => { need(a, 2, 2)?; let p = a[0].arr()?; arr(Arr { class: Class::Double, ..a[1].arr()?.map(|x| p.v.iter().fold(0.0, |s, c| s * x + c)) }) }
        "polyfit" => {
            need(a, 3, 3)?;
            let (x, y, k) = (a[0].arr()?, a[1].arr()?, a[2].whole()?);
            if x.v.len() != y.v.len() || k > 50 { return no("As many values for y as for x are needed, and a degree up to 50") }
            if k >= x.v.len() { r.note("There are fewer points than a curve of this degree needs, so it is not the only one") }
            let m = x.v.len();
            let v = Arr::new(Class::Double, vec![m, k + 1], (0..=k).flat_map(|j| x.v.iter().map(move |x| x.powi((k - j) as i32))).collect());
            arr(algebra::divide(&v, &Arr::col(y.v.clone()), &mut |s| r.note(s))?.turned())
        }
        "polyder" => { need(a, 1, 1)?; let p = &a[0].arr()?.v; let k = p.len(); arr(Arr::row(if k < 2 { vec![0.0] } else { p[..k - 1].iter().enumerate().map(|(j, c)| c * (k - 1 - j) as f64).collect() })) }
        "polyint" => { need(a, 1, 1)?; let p = &a[0].arr()?.v; let k = p.len(); arr(Arr::row(p.iter().enumerate().map(|(j, c)| c / (k - j) as f64).chain([0.0]).collect())) }
        "roots" => { need(a, 1, 1)?; let p = a[0].arr()?; arr(Arr::col(algebra::roots(&p.v)?)) }
        "conv" => { need(a, 2, 3)?; let (x, y) = (a[0].arr()?, a[1].arr()?); if x.v.is_empty() || y.v.is_empty() { return no("Both need values") } r.spend(x.v.len().saturating_mul(y.v.len()))?; let mut z = vec![0.0; x.v.len() + y.v.len() - 1]; for (i, p) in x.v.iter().enumerate() { for (j, q) in y.v.iter().enumerate() { z[i + j] += p * q } } if let Some(t) = a.get(2) { match &*t.string()? { "same" => { let s = y.v.len() / 2; z = z[s..s + x.v.len()].to_vec() } "full" => {} "valid" => z = if x.v.len() >= y.v.len() { z[y.v.len() - 1..x.v.len()].to_vec() } else { vec![] }, _ => return no("The kind is 'full', 'same' or 'valid'") } } let o = if a.get(2).is_none_or(|t| t.string().is_ok_and(|s| &*s == "full")) && y.v.len() >= x.v.len() { &y } else { &x }; /* it lies as the longer one does, and of two equal ones as the second */ arr(if o.dims[1] == 1 && o.dims[0] > 1 { Arr::col(z) } else { Arr::row(z) }) }
        "deconv" => { need(a, 2, 2)?; let (x, y) = (a[0].arr()?, a[1].arr()?); if y.v.first().is_none_or(|c| *c == 0.0) { return no("The divisor must not begin with 0") } let mut l = x.v.clone(); let k = y.v.len(); if l.len() < k { return Ok(vec![V::num(0.0), a[0].clone()]) } let mut q = vec![]; for i in 0..=l.len() - k { let c = l[i] / y.v[0]; q.push(c); for (j, d) in y.v.iter().enumerate() { l[i + j] -= c * d } } Ok(vec![V::Arr(Arr::row(q)), V::Arr(Arr::row(l))]) }
        "filter" => { need(a, 3, 3)?; let (b, c, x) = (a[0].arr()?, a[1].arr()?, a[2].arr()?); if c.v.first().is_none_or(|c| *c == 0.0) { return no("The second list must not begin with 0") } r.spend(x.v.len().saturating_mul(b.v.len() + c.v.len()))?; let k = x.along(); let c0 = c.v[0]; arr(fibres(x, k, |l| { let mut y: Vec<f64> = Vec::with_capacity(l.len()); for i in 0..l.len() { let s: f64 = b.v.iter().enumerate().filter(|(j, _)| *j <= i).map(|(j, b)| b * l[i - j]).sum::<f64>() - c.v.iter().enumerate().skip(1).filter(|(j, _)| *j <= i).map(|(j, a)| a * y[i - j]).sum::<f64>(); y.push(s / c0) } y })) }
        "interp1" => {
            need(a, 3, 5)?;
            let (x, y, q) = (a[0].arr()?, a[1].arr()?, a[2].arr()?);
            let how = match a.get(3) { Some(t) => t.string()?, None => "linear".into() };
            let beyond = a.get(4).is_some();
            if !matches!(&how[..], "linear" | "nearest" | "previous" | "next") || a.get(4).is_some_and(|t| !t.is_text() || t.string().is_ok_and(|t| t != "extrap")) { return no("The ways are 'linear', 'nearest', 'previous' and 'next', and behind it 'extrap'") }
            if x.v.len() != y.v.len() || x.v.len() < 2 { return no("As many values for y as for x are needed, and at least two") }
            let mut p: Vec<(f64, f64)> = x.v.iter().copied().zip(y.v.iter().copied()).collect();
            p.sort_by(|a, b| order(&a.0, &b.0));
            if p.windows(2).any(|w| w[0].0 == w[1].0) { return no("The values of x have to be different") }
            let m = p.len();
            arr(Arr { class: Class::Double, ..q.map(|t| {
                if t.is_nan() || !beyond && (t < p[0].0 || t > p[m - 1].0) { return f64::NAN }
                let k = p.partition_point(|a| a.0 <= t).clamp(1, m - 1);
                let ((x0, y0), (x1, y1)) = (p[k - 1], p[k]);
                match &how[..] { "linear" => y0 + (y1 - y0) * (t - x0) / (x1 - x0), "nearest" => if t - x0 < x1 - t { y0 } else { y1 }, "previous" => if t >= x1 { y1 } else { y0 }, _ => if t <= x0 { y0 } else { y1 } }
            }) })
        }
        "trapz" | "cumtrapz" => { need(a, 1, 2)?; let y = a[a.len() - 1].arr()?; let x = if a.len() == 2 { Some(a[0].arr()?) } else { None }; let k = y.along(); if x.is_some_and(|x| x.v.len() != y.dims[k]) { return no("As many values for x as for y are needed") } let step = |i: usize| x.map_or(1.0, |x| x.v[i + 1] - x.v[i]); let sum = |l: &[f64]| { let mut s = 0.0; let mut v = vec![0.0]; for i in 0..l.len().saturating_sub(1) { s += step(i) * (l[i] + l[i + 1]) / 2.0; v.push(s) } v }; arr(fibres(y, k, |l| { let v = sum(l); if n == "trapz" { vec![v[v.len() - 1]] } else { v } })) }
        "fzero" => {
            need(a, 2, 2)?;
            let s = a[1].arr()?.v.clone();
            let (mut lo, mut hi) = match s[..] {
                [x, y] => (x, y),
                [x] => { let mut d = if x == 0.0 { 0.02 } else { x.abs() / 50.0 }; let f = r.number(&a[0], x)?; if f == 0.0 { return num(x) } loop { let (p, q) = (r.number(&a[0], x - d)?, r.number(&a[0], x + d)?); if p.is_finite() && (p < 0.0) != (f < 0.0) { break (x - d, x) } if q.is_finite() && (q < 0.0) != (f < 0.0) { break (x, x + d) } d *= 1.414; if d > 1e12 { return no("No change of sign was found near the start. Give two places between which the function goes through 0") } } }
                _ => return no("The start is one place, or two with the 0 between them"),
            };
            let (mut p, q) = (r.number(&a[0], lo)?, r.number(&a[0], hi)?);
            if p == 0.0 { return num(lo) }
            if q == 0.0 { return num(hi) }
            if (p < 0.0) == (q < 0.0) || p.is_nan() || q.is_nan() { return no("The function has to have different signs at the two places") }
            for _ in 0..200 { let m = lo + (hi - lo) / 2.0; if m == lo || m == hi { break } let y = r.number(&a[0], m)?; if y == 0.0 { return num(m) } if y.is_nan() { return no("The function is NaN on the way") } if (y < 0.0) == (p < 0.0) { lo = m; p = y } else { hi = m } }
            // 1/x changes its sign without a 0
            let (y0, y1) = (r.number(&a[0], lo)?, r.number(&a[0], hi)?);
            if y0.abs().max(y1.abs()) > 1e3 * q.abs().max(1.0) { return no("The function changes its sign there by a jump, and not through 0") }
            num(if y0.abs() <= y1.abs() { lo } else { hi })
        }
        "integral" | "quad" | "quadgk" => {
            need(a, 3, 3)?;
            let (x, y) = (a[1].scalar()?, a[2].scalar()?);
            if !x.is_finite() || !y.is_finite() { return no("Both ends have to be finite here. Ask Quod without a program for the others") }
            r.note("The integral is a sum over chosen places with a tolerance of 10^-10; its error is estimated and not proved");
            num(algebra::integral(&mut |v: &[f64]| { let o = r.use_fun(&a[0], vec![V::Arr(Arr::row(v.to_vec()))], 1)?; let Some(o) = o.first() else { return no("The function gives no value") }; let o = o.arr()?; if o.v.len() == v.len() { Ok(o.v.clone()) } else if o.v.len() == 1 { no("The function has to work element by element: write .* and .^") } else { no("The function gives another number of values than it gets") } }, x, y)?)
        }

        // ---------- texts ----------
        "num2str" => { need(a, 1, 2)?; let V::Arr(x) = &a[0] else { return no("A number is needed here") }; if x.class == Class::Char || a.get(1).is_some_and(V::is_text) || x.rows() < 2 { return string(&text::number(&a[0], a.get(1))?) } let l = text::numbers(x, match a.get(1) { Some(d) => Some(d.whole()?), None => None })?; let w = l.iter().map(String::len).max().unwrap_or(0); Ok(vec![beside(0, l.iter().map(|t| V::text(&format!("{t:<w$}"))).collect())?]) }
        "int2str" => { need(a, 1, 1)?; string(&text::number(&V::Arr(a[0].arr()?.map(round)), None)?) }
        "mat2str" => { need(a, 1, 2)?; let d = match a.get(1) { Some(d) => d.whole()?, None => 15 }; string(&text::matrix(a[0].arr()?, d)) }
        "disp" | "display" => { need(a, 1, 1)?; let t = text::plain(&a[0], r.long); r.say(&t)?; Ok(vec![]) }
        "fprintf" | "printf" => { let mut a = a; if a.first().is_some_and(|x| !x.is_text() && matches!(x.scalar(), Ok(1.0 | 2.0))) && a.len() > 1 { a = &a[1..] } need(a, 1, 999)?; let t = if a[0].is_text() { text::format(&a[0].string()?, &a[1..])? } else { text::format("%g", a)? }; r.say(&t)?; Ok(vec![]) }
        "sprintf" => { need(a, 1, 999)?; let t = text::format(&a[0].string()?, &a[1..])?; Ok(vec![retext(&t, &a[0])]) }
        "strcmp" => { need(a, 2, 2)?; compare(&a[0], &a[1], &|x, y| x == y) } "strcmpi" => { need(a, 2, 2)?; compare(&a[0], &a[1], &|x, y| x.to_lowercase() == y.to_lowercase()) }
        "strncmp" | "strncmpi" => { need(a, 3, 3)?; let k = a[2].whole()?; let low = n == "strncmpi"; compare(&a[0], &a[1], &move |x, y| { let f = |t: &str| -> Option<String> { let t: String = if low { t.to_lowercase() } else { t.into() }; let c: Vec<char> = t.chars().collect(); (c.len() >= k).then(|| c[..k].iter().collect()) }; matches!((f(x), f(y)), (Some(x), Some(y)) if x == y) }) }
        "strcat" => {
            need(a, 1, 99)?;
            if let Some(V::Cell(d, _)) = a.iter().find(|v| matches!(v, V::Cell(..))) { let m = count(d); let l: Vec<Vec<String>> = a.iter().map(texts).collect::<W<_>>()?; if l.iter().any(|t| t.len() != 1 && t.len() != m) { return no("The cells need the same size") } return Ok(vec![V::Cell(d.clone(), (0..m).map(|k| V::text(&l.iter().map(|t| &t[if t.len() == 1 { 0 } else { k }][..]).collect::<String>())).collect())]) }
            // Spaces at the ends of texts in single quotes get lost, as everywhere with this function
            let two = a.iter().any(|v| matches!(v, V::Arr(a) if a.two));
            let mut t = String::new();
            for v in a { let s = v.string()?; t.push_str(if two { &s } else { s.trim_end() }) }
            Ok(vec![retext(&t, if two { a.iter().find(|v| matches!(v, V::Arr(a) if a.two)).unwrap_or(&a[0]) } else { &a[0] })])
        }
        "strfind" => { need(a, 2, 2)?; let (t, p): (Vec<char>, Vec<char>) = (a[0].string()?.chars().collect(), a[1].string()?.chars().collect()); if p.is_empty() || t.len() < p.len() { return arr(Arr::new(Class::Double, vec![0, 0], vec![])) } let v: Vec<f64> = t.windows(p.len()).enumerate().filter(|w| w.1 == p).map(|w| w.0 as f64 + 1.0).collect(); arr(if v.is_empty() { Arr::new(Class::Double, vec![0, 0], v) } else { Arr::row(v) }) }
        "strrep" => { need(a, 3, 3)?; let (x, y) = (a[1].string()?, a[2].string()?); if x.is_empty() { return Ok(vec![a[0].clone()]) } each_text(&a[0], &|t| Ok(retext(&replaced(t, &x, &y), &a[0]))) }
        "contains" | "startsWith" | "endsWith" => { need(a, 2, 2)?; let p = texts(&a[1])?; let f = |t: &str| p.iter().any(|p| match n { "contains" => t.contains(&p[..]), "startsWith" => t.starts_with(&p[..]), _ => t.ends_with(&p[..]) }); match &a[0] { V::Cell(d, _) => arr(Arr::new(Class::Logical, d.clone(), texts(&a[0])?.iter().map(|t| f(t) as u8 as f64).collect())), t => yes(f(&t.string()?)) } }
        "lower" | "tolower" => { need(a, 1, 1)?; each_text(&a[0], &|t| Ok(retext(&t.to_lowercase(), &a[0]))) } "upper" | "toupper" => { need(a, 1, 1)?; each_text(&a[0], &|t| Ok(retext(&t.to_uppercase(), &a[0]))) }
        "strtrim" => { need(a, 1, 1)?; each_text(&a[0], &|t| Ok(retext(t.trim(), &a[0]))) } "deblank" => { need(a, 1, 1)?; each_text(&a[0], &|t| Ok(retext(t.trim_end(), &a[0]))) }
        "blanks" => { need(a, 1, 1)?; let k = a[0].whole()?; if k > crate::MOST { return no(crate::BIG) } string(&" ".repeat(k)) }
        "strsplit" | "split" => {
            // Signs in a row are one cut, unless somebody says that they are not
            let own = n == "strsplit" && a.len() == 4 && a[2].string().is_ok_and(|t| t.eq_ignore_ascii_case("CollapseDelimiters"));
            need(a, 1, if own { 4 } else { 2 })?;
            let one = n == "strsplit" && !(own && a[3].scalar()? == 0.0);
            let t = a[0].string()?; let v: Vec<V> = match a.get(1) { Some(d) => { let d = texts(d)?; let d: Vec<&str> = d.iter().map(String::as_str).filter(|d| !d.is_empty()).collect(); if d.is_empty() { return no("The text that separates is empty") } let mut parts = vec![]; let mut rest = &t[..]; while let Some((k, d)) = d.iter().filter_map(|d| Some((rest.find(d)?, *d))).min_by_key(|x| (x.0, usize::MAX - x.1.len())) { parts.push(V::text(&rest[..k])); rest = &rest[k + d.len()..]; while let Some(r) = rest_after(rest, &a[1]).filter(|_| one) { rest = r } } parts.push(V::text(rest)); parts } None => t.split_whitespace().map(V::text).collect() }; Ok(vec![if n == "split" { cell_col(v) } else { cell_row(v) }]) }
        "strjoin" | "join" => { need(a, 1, 2)?; let d = match a.get(1) { Some(d) => text::format(&d.string()?.replace('%', "%%"), &[])?, None => " ".into() }; let V::Cell(..) = &a[0] else { return no("A cell of texts is needed here") }; string(&texts(&a[0])?.join(&d)) }
        "str2double" => { need(a, 1, 1)?; match &a[0] { V::Cell(d, c) => arr(Arr::new(Class::Double, d.clone(), c.iter().map(|t| t.string().map_or(f64::NAN, |t| to_number(&t))).collect())), t => num(t.string().map_or(f64::NAN, |t| to_number(&t))) } }
        "str2num" => { need(a, 1, 1)?; let t = a[0].string()?; let t = t.trim().trim_start_matches('[').trim_end_matches(']'); let rows: Vec<Vec<f64>> = t.split(';').map(|r| r.split([' ', ',']).filter(|w| !w.is_empty()).map(to_number).collect()).collect(); if rows.iter().any(|r| r.len() != rows[0].len() || r.iter().any(|x| x.is_nan())) { return no("Only numbers are read here, and no formulas") } let m = rows.len(); arr(Arr::new(Class::Double, vec![m, rows[0].len()], (0..rows[0].len()).flat_map(|j| rows.iter().map(move |r| r[j])).collect())) }
        "isspace" => { need(a, 1, 1)?; let t = a[0].is_text(); truths(a[0].arr()?, |x| t && matches!(x as u32, 9..=13 | 32)) } "isletter" => { need(a, 1, 1)?; let t = a[0].is_text(); truths(a[0].arr()?, |x| t && char::from_u32(x as u32).is_some_and(char::is_alphabetic)) } "isdigit" => { need(a, 1, 1)?; let t = a[0].is_text(); truths(a[0].arr()?, |x| t && (48.0..58.0).contains(&x)) }
        "dec2bin" | "dec2hex" | "dec2base" => { let two = n == "dec2base"; need(a, 1 + two as usize, 2 + two as usize)?; let mut x = a[0].scalar()?; if x < 0.0 || x.fract() != 0.0 || x > 9007199254740992.0 { return no("A whole number from 0 on is needed") } let b = match n { "dec2bin" => 2.0, "dec2hex" => 16.0, _ => a[1].scalar()? }; if !(2.0..=36.0).contains(&b) || b.fract() != 0.0 { return no("The base is a whole number from 2 to 36") } let mut t = vec![]; while x > 0.0 || t.is_empty() { t.push(char::from_digit((x % b) as u32, 36).unwrap_or('0').to_ascii_uppercase()); x = (x / b).floor() } let w = match a.get(1 + two as usize) { Some(w) => w.whole()?.min(1000), None => 1 }; while t.len() < w { t.push('0') } string(&t.iter().rev().collect::<String>()) }
        "bin2dec" | "hex2dec" => { need(a, 1, 1)?; let b = if n == "bin2dec" { 2 } else { 16 }; let t = a[0].string()?.replace(' ', ""); let mut x = 0.0; for c in t.chars() { match c.to_digit(b) { Some(d) => x = x * b as f64 + d as f64, None => return no(format!("{c} is no digit of this base")) } } num(x) }

        // ---------- classes, cells, structures ----------
        "double" | "single" | "logical" | "int8" | "int16" | "int32" | "int64" | "uint8" | "uint16" | "uint32" | "uint64" => { need(a, 1, 1)?; let x = a[0].arr()?; let Some(c) = Class::of(n) else { return no("There is no such class") }; if x.two { return no("A text in \"two\" quotes becomes a number with str2double") } if c == Class::Logical { if x.v.iter().any(|x| x.is_nan()) { return no("NaN is neither true nor false") } return truths(x, |x| x != 0.0) } if matches!(c, Class::Int(64, _)) && x.v.iter().any(|x| x.abs() > 9007199254740992.0) { return no("Whole numbers of 64 bits are kept here only up to 9007199254740992") } arr(x.clone().with(c)) }
        "char" => { need(a, 1, 99)?; if a.len() == 1 { if let V::Arr(x) = &a[0] { if x.v.iter().any(|x| char::from_u32(*x as u32).is_none() || *x < 0.0) { return no("There is no letter with this number") } let mut y = x.clone(); y.class = Class::Char; y.two = false; return arr(y) } } let l: Vec<String> = a.iter().map(texts).collect::<W<Vec<_>>>()?.into_iter().flatten().collect(); let w = l.iter().map(|t| t.chars().count()).max().unwrap_or(0); Ok(vec![beside(0, l.iter().map(|t| V::text(&(t.clone() + &" ".repeat(w - t.chars().count())))).collect())?]) }
        "string" => { need(a, 1, 1)?; let t = if a[0].is_text() { a[0].string()? } else { text::number(&a[0], None)? }; let mut x = Arr::text(&t); x.two = true; arr(x) }
        "class" => { need(a, 1, 1)?; string(&a[0].class()) }
        "isa" => { need(a, 2, 2)?; let (c, t) = (a[0].class(), a[1].string()?); yes(c == t || match &t[..] { "numeric" => c == "double" || c == "single" || c.contains("int"), "float" => c == "double" || c == "single", "integer" => c.contains("int"), _ => false }) }
        "ischar" => { need(a, 1, 1)?; yes(a[0].class() == "char") } "isstring" => { need(a, 1, 1)?; yes(a[0].class() == "string") } "iscell" => { need(a, 1, 1)?; yes(matches!(a[0], V::Cell(..))) } "isstruct" => { need(a, 1, 1)?; yes(matches!(a[0], V::Struct(_))) } "islogical" => { need(a, 1, 1)?; yes(a[0].class() == "logical") }
        "isnumeric" => { need(a, 1, 1)?; let c = a[0].class(); yes(c == "double" || c == "single" || c.contains("int")) } "isreal" => { need(a, 1, 1)?; yes(matches!(a[0], V::Arr(_))) } "isfloat" => { need(a, 1, 1)?; let c = a[0].class(); yes(c == "double" || c == "single") } "isinteger" => { need(a, 1, 1)?; yes(a[0].class().contains("int")) }
        "iscellstr" => { need(a, 1, 1)?; yes(matches!(&a[0], V::Cell(_, c) if c.iter().all(V::is_text))) }
        "isequal" => { need(a, 2, 99)?; yes(a.windows(2).all(|w| same(&w[0], &w[1]))) }
        "cell" => { let (d, _) = shape(a)?; let m = count(&d); Ok(vec![V::Cell(trim(d), vec![V::Arr(Arr::new(Class::Double, vec![0, 0], vec![])); m])]) }
        "num2cell" => { need(a, 1, 1)?; let x = a[0].arr()?; Ok(vec![V::Cell(x.dims.clone(), x.v.iter().map(|v| V::Arr(Arr::new(x.class, vec![1, 1], vec![*v]))).collect())]) }
        "cell2mat" => { need(a, 1, 1)?; let V::Cell(d, c) = &a[0] else { return no("A cell is needed here") }; if c.is_empty() { return arr(Arr::new(Class::Double, vec![0, 0], vec![])) } let rows = (0..d[0]).map(|i| beside(1, (0..count(&d[1..])).map(|j| c[i + j * d[0]].clone()).collect())).collect::<W<Vec<_>>>()?; Ok(vec![beside(0, rows)?]) }
        "struct" => { if a.len() % 2 == 1 { return no("Names and values come in pairs: struct('name', 'Ann', 'age', 30)") } let mut v: Vec<(String, V)> = vec![]; for p in a.chunks(2) { let x = match &p[1] { V::Cell(d, c) if d == &[1, 1] => c[0].clone(), V::Cell(..) => return no("Lists of structures are not here yet. Put a cell into another one: {{1, 2}}"), o => o.clone() }; let k = p[0].string()?; v.retain(|f| f.0 != k); v.push((k, x)) } Ok(vec![V::Struct(v)]) }
        "fieldnames" => { need(a, 1, 1)?; let V::Struct(f) = &a[0] else { return no("A structure is needed here") }; Ok(vec![cell_col(f.iter().map(|f| V::text(&f.0)).collect())]) }
        "isfield" => { need(a, 2, 2)?; let has = |t: &V| matches!((&a[0], t.string()), (V::Struct(f), Ok(t)) if f.iter().any(|f| f.0 == t)); match &a[1] { V::Cell(d, c) => arr(Arr::new(Class::Logical, d.clone(), c.iter().map(|t| has(t) as u8 as f64).collect())), t => yes(has(t)) } }
        "rmfield" => { need(a, 2, 2)?; let V::Struct(f) = &a[0] else { return no("A structure is needed here") }; let t = texts(&a[1])?; if let Some(t) = t.iter().find(|t| !f.iter().any(|f| f.0 == **t)) { return no(format!("There is no {t} in it")) } Ok(vec![V::Struct(f.iter().filter(|f| !t.contains(&f.0)).cloned().collect())]) }
        "getfield" => { need(a, 2, 2)?; let (V::Struct(f), t) = (&a[0], a[1].string()?) else { return no("A structure is needed here") }; match f.iter().find(|f| f.0 == t) { Some(f) => Ok(vec![f.1.clone()]), None => no(format!("There is no {t} in it")) } }
        "setfield" => { need(a, 3, 3)?; let (V::Struct(f), t) = (&a[0], a[1].string()?) else { return no("A structure is needed here") }; let mut f = f.clone(); match f.iter_mut().find(|f| f.0 == t) { Some(f) => f.1 = a[2].clone(), None => f.push((t, a[2].clone())) } Ok(vec![V::Struct(f)]) }
        "feval" => { need(a, 1, 99)?; r.use_fun(&a[0], a[1..].to_vec(), want) }
        "func2str" => { need(a, 1, 1)?; let V::Fun(_) = &a[0] else { return no("A function is needed here") }; string(text::plain(&a[0], false).trim().trim_start_matches(|c| c == '@' && !text::plain(&a[0], false).contains("@("))) }
        "str2func" => { need(a, 1, 1)?; let t = a[0].string()?; if t.trim_start().starts_with('@') { let p = crate::syntax::program(&format!("f = {t};")).map_err(|b| b.1)?; let Some(crate::syntax::S::Set(_, e, _)) = p.main.first().map(|l| &l.what) else { return no("This is no function") }; return Ok(vec![r.eval(e)?]) } if !r.knows(&t) { return no(format!("There is no function {t} here")) } Ok(vec![V::Fun(std::rc::Rc::new(Func::Named(t)))]) }
        "arrayfun" | "cellfun" | "structfun" => {
            need(a, 2, 99)?;
            let mut a = a.to_vec();
            let mut uniform = true;
            while a.len() >= 4 && a[a.len() - 2].is_text() && a[a.len() - 2].string()?.eq_ignore_ascii_case("UniformOutput") { uniform = a[a.len() - 1].holds()?; a.truncate(a.len() - 2) }
            if n == "structfun" { let V::Struct(f) = &a[1] else { return no("A structure is needed here") }; a[1] = cell_col(f.iter().map(|f| f.1.clone()).collect()) }
            let d = a[1].dims();
            if a[2..].iter().any(|x| x.dims() != d) { return no("All need the same size") }
            if n == "cellfun" && a[1..].iter().any(|x| !matches!(x, V::Cell(..))) { return no("cellfun needs a cell; for an array there is arrayfun") }
            let m = count(&d);
            let k = want.max(1);
            let mut out: Vec<Vec<V>> = vec![vec![]; k];
            for i in 0..m {
                r.spend(4)?;
                let x = a[1..].iter().map(|x| match x { V::Cell(_, c) if n != "arrayfun" => Ok(c[i].clone()), x => part(x, &[At::These(vec![i], vec![1, 1])]) }).collect::<W<Vec<_>>>()?;
                let v = r.use_fun(&a[0], x, want)?;
                if v.len() < want.max(1) { if want == 0 { continue } return no("The function gives no value") }
                for (o, v) in out.iter_mut().zip(v) { o.push(v) }
            }
            out.into_iter().filter(|o| o.len() == m).map(|o| {
                if !uniform { return Ok(V::Cell(d.clone(), o)) }
                let mut c = None;
                let v = o.iter().map(|v| match v { V::Arr(x) if x.v.len() == 1 => { let k = *c.get_or_insert(x.class); if k != x.class { return no("The function gives values of different classes") } Ok(x.v[0]) } _ => no("The function does not give one number each time. Add 'UniformOutput', false to get a cell") }).collect::<W<Vec<_>>>()?;
                Ok(V::Arr(Arr::new(c.unwrap_or(Class::Double), d.clone(), v)))
            }).collect()
        }
        "bsxfun" => { need(a, 3, 3)?; let d = spread(&a[1].dims(), &a[2].dims())?; if count(&d) > crate::MOST { return no(crate::BIG) } let grow = |v: &V| -> W<V> { let z = Arr::new(Class::Double, d.clone(), vec![0.0; count(&d)]); let mut x = each(v.arr()?, &z, |x, _| x)?; x.class = v.arr()?.class; Ok(V::Arr(x)) }; let (x, y) = (grow(&a[1])?, grow(&a[2])?); r.use_fun(&a[0], vec![x, y], 1) }
        "deal" => { need(a, 1, 99)?; if a.len() == 1 { return Ok(vec![a[0].clone(); want.max(1)]) } if a.len() != want.max(1) { return no("As many values as names are needed, or one for all") } Ok(a.to_vec()) }

        // ---------- the program itself ----------
        "nargin" => num(r.given().0 as f64), "nargout" => num(r.given().1 as f64),
        "exist" => { need(a, 1, 2)?; let t = a[0].string()?; num(if r.has(&t) { 1.0 } else if r.knows(&t) { 2.0 } else { 0.0 }) }
        "isvarname" => { need(a, 1, 1)?; let t = a[0].string().unwrap_or_default(); yes(t.starts_with(|c: char| c.is_ascii_alphabetic()) && t.chars().all(|c| c.is_ascii_alphanumeric() || c == '_')) }
        "error" => { need(a, 1, 99)?; let k = (a.len() > 1 && a[0].is_text() && a[1].is_text() && a[0].string()?.contains(':') && !a[0].string()?.contains([' ', '%'])) as usize; let t = if a.len() - k == 1 { a[k].string()? } else { text::format(&a[k].string()?, &a[k + 1..])? }; Err(if t.is_empty() { "The program has stopped itself".into() } else { t }) }
        "assert" => { need(a, 1, 99)?; if a[0].holds()? { Ok(vec![]) } else if a.len() > 1 && a[1].is_text() { Err(text::format(&a[1].string()?, &a[2..])?) } else { no("An assertion of the program does not hold") } }
        "warning" => { if a.first().is_some_and(|t| t.string().is_ok_and(|t| matches!(&t[..], "on" | "off"))) { return Ok(vec![]) } need(a, 1, 99)?; let t = text::format(&a[0].string()?, &a[1..])?; r.say(&format!("Warning: {t}\n"))?; Ok(vec![]) }
        "tic" => { r.note("tic and toc are passed over: nothing here measures time"); Ok(vec![]) }
        "toc" => { if want > 0 { return no("Nothing here measures time, so there is no value for toc") } r.note("tic and toc are passed over: nothing here measures time"); Ok(vec![]) }
        "clear" | "clearvars" => { let t = a.iter().map(V::string).collect::<W<Vec<_>>>()?; if t.is_empty() || t.iter().any(|t| t == "all") { r.names().clear() } else { for t in t { r.names().remove(&t); } } Ok(vec![]) }
        "clc" | "more" | "pause" | "drawnow" | "beep" => Ok(vec![]),
        "format" => { r.long = match a { [] => false, [t, ..] => match &*t.string()?.to_lowercase() { "long" | "longg" => true, "short" | "shortg" | "compact" | "loose" => false, _ => return no("The formats here are short and long") } }; Ok(vec![]) }

        // ---------- plots ----------
        "figure" | "subplot" | "close" | "clf" => { match n { "figure" => r.flush(), "subplot" => { r.fig.next(); r.note("The parts of a figure stand one below the other here") } _ => if n == "clf" { r.fig.clear() } else { r.flush() } } Ok(vec![]) }
        "hold" => { r.fig.hold(match a.first() { Some(t) => Some(t.string()? == "on"), None => None }); Ok(vec![]) }
        "plot" | "semilogx" | "semilogy" | "loglog" | "scatter" => { need(a, 1, 99)?; let v = if n == "scatter" { need(a, 2, 9)?; let mut v = a[..2].to_vec(); v.extend(a[2..].iter().filter(|x| x.is_text()).cloned()); v } else { a.to_vec() }; r.fig.plot(&v, [matches!(n, "semilogx" | "loglog"), matches!(n, "semilogy" | "loglog")], n == "scatter")?; Ok(vec![]) }
        "stem" => { need(a, 1, 2)?; let y = a[a.len() - 1].arr()?; let x = if a.len() == 2 { a[0].arr()?.v.clone() } else { (1..=y.v.len()).map(|k| k as f64).collect() }; if x.len() != y.v.len() { return no("As many values for x as for y are needed") } let p = Expr::list(x.iter().zip(&y.v).map(|(x, y)| Expr::list(vec![Expr::real(*x), Expr::real(*y)])).collect()); r.fig.whole("ListPlot", vec![p, Expr::call("Rule", vec![Expr::sym("Filling"), Expr::sym("Axis")])])?; Ok(vec![]) }
        "bar" | "barh" | "hist" | "histogram" => {
            need(a, 1, 2)?;
            let real = |v: &[f64]| Expr::list(v.iter().map(|x| Expr::real(*x)).collect());
            if n.starts_with("bar") {
                let y = a[a.len() - 1].arr()?;
                let mut o = vec![if y.is_vector() { real(&y.v) } else { Expr::list((0..y.rows()).map(|i| real(&(0..y.cols()).map(|j| y.at(i, j)).collect::<Vec<_>>())).collect()) }];
                if a.len() == 2 { let l = a[0].arr()?; let m = if y.is_vector() { y.v.len() } else { y.rows() }; if l.v.len() != m { return no("As many places as bars are needed") } o.push(Expr::call("Rule", vec![Expr::sym("ChartLabels"), Expr::list(l.v.iter().map(|x| text::number(&V::num(*x), None).map(|t| Expr::str(&t))).collect::<W<_>>()?)])) }
                if n == "barh" { o.push(Expr::call("Rule", vec![Expr::sym("BarOrigin"), Expr::sym("Left")])) }
                r.fig.whole("BarChart", o)?;
            } else {
                let x = a[0].arr()?;
                let v: Vec<f64> = x.v.iter().copied().filter(|x| x.is_finite()).collect();
                if v.is_empty() { return no("There are no values") }
                // hist takes ten parts of the same width from the smallest to the largest; histogram looks for round ones itself
                let parts = match a.get(1) { None if n == "histogram" => { r.fig.whole("Histogram", vec![real(&v)])?; return Ok(vec![]) } None => 10, Some(b) if b.arr()?.v.len() == 1 => b.whole()?, Some(_) => return no("Give the number of parts, as in hist(x, 20). Edges and centres of your own are not here yet") };
                if !(1..=200).contains(&parts) { return no("Between 1 and 200 parts can be drawn") }
                let (lo, hi) = v.iter().fold((f64::INFINITY, f64::NEG_INFINITY), |s, x| (s.0.min(*x), s.1.max(*x)));
                let (lo, wide) = if hi > lo { (lo, (hi - lo) / parts as f64) } else { (lo - 0.5, 1.0 / parts as f64) };
                let mut count = vec![0i64; parts];
                for x in &v { count[(((x - lo) / wide) as usize).min(parts - 1)] += 1 }
                // The number under a bar is the middle of its part
                let middle = (0..parts).map(|k| Expr::str(&if parts > 25 && k % (parts / 10) != 0 { String::new() } else { text::number(&V::num(lo + (k as f64 + 0.5) * wide), Some(&V::num(3.0))).unwrap_or_default() })).collect();
                r.fig.whole("BarChart", vec![Expr::list(count.into_iter().map(Expr::from).collect()), Expr::call("Rule", vec![Expr::sym("ChartLabels"), Expr::list(middle)])])?;
            }
            Ok(vec![])
        }
        "title" | "xlabel" | "ylabel" => { need(a, 1, 99)?; let t = if a[0].is_text() { texts(&cell_row(a.to_vec()))?.join(" ") } else { text::number(&a[0], None)? }; match n { "title" => r.fig.title(t), "xlabel" => r.fig.label(0, t), _ => r.fig.label(1, t) } Ok(vec![]) }
        "legend" => { let mut t = vec![]; for v in a { if let V::Cell(..) = v { t.extend(texts(v)?) } else { t.push(v.string()?) } } if let Some(k) = t.iter().position(|t| t.eq_ignore_ascii_case("location")) { t.truncate(k) } r.fig.names(t.into_iter().filter(|t| !matches!(&t[..], "on" | "show" | "off")).collect()); Ok(vec![]) }
        "xlim" | "ylim" => { need(a, 1, 1)?; let l = a[0].arr()?; let [lo, hi] = l.v[..] else { return no("Two numbers are needed: xlim([0 10])") }; if lo >= hi { return no("The smaller number comes first") } r.fig.lim((n == "ylim") as usize, (lo, hi)); Ok(vec![]) }
        "axis" => { match a { [t] if t.is_text() => match &*t.string()? { "equal" | "image" | "square" => r.fig.equal(), "tight" | "auto" | "normal" | "on" | "xy" => {} o => return no(format!("The axis {o} is not here yet")) }, [l] => { let l = l.arr()?; let [a, b, c, d] = l.v[..] else { return no("Four numbers are needed: axis([0 10 -1 1])") }; if a >= b || c >= d { return no("The smaller number comes first") } r.fig.lim(0, (a, b)); r.fig.lim(1, (c, d)) } _ => return no("One value is needed") } Ok(vec![]) }
        "grid" => { r.fig.grid(a.first().is_none_or(|t| t.string().is_ok_and(|t| t != "off"))); Ok(vec![]) }
        _ => no("is in the list of functions and has no code"),
    }
}
