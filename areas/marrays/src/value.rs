//! What a name can hold: arrays of numbers, letters and truths, cells, structures, functions. Columns come first.
use crate::syntax::E;
use std::rc::Rc;

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Class {
    Double,
    Single,
    Logical,
    Char,
    /// Bits, and whether there are negative ones.
    Int(u8, bool),
}
impl Class {
    pub fn name(self) -> String {
        match self { Class::Double => "double".into(), Class::Single => "single".into(), Class::Logical => "logical".into(), Class::Char => "char".into(), Class::Int(b, s) => format!("{}int{b}", if s { "" } else { "u" }) }
    }
    pub fn of(n: &str) -> Option<Class> {
        Some(match n { "double" => Class::Double, "single" => Class::Single, "logical" => Class::Logical, "char" => Class::Char, _ => { let (s, b) = match n.strip_prefix("uint") { Some(b) => (false, b), None => (true, n.strip_prefix("int")?) }; Class::Int(match b { "8" => 8, "16" => 16, "32" => 32, "64" => 64, _ => return None }, s) } })
    }
    pub fn ends(self) -> (f64, f64) {
        match self { Class::Int(b, true) => (-(2f64.powi(b as i32 - 1)), 2f64.powi(b as i32 - 1) - 1.0), Class::Int(b, _) => (0.0, 2f64.powi(b as i32) - 1.0), Class::Single => (-f32::MAX as f64, f32::MAX as f64), _ => (f64::MIN, f64::MAX) }
    }
    /// The number as this class keeps it: whole numbers are rounded and stop at their limits.
    pub fn keep(self, x: f64) -> f64 {
        match self { Class::Int(..) => { let (lo, hi) = self.ends(); if x.is_nan() { 0.0 } else { round(x).clamp(lo, hi) } } Class::Single => x as f32 as f64, _ => x }
    }
}
/// Half goes away from zero.
pub fn round(x: f64) -> f64 { x.round() }

#[derive(Clone, Debug, PartialEq)]
pub struct Arr {
    pub class: Class,
    /// Two or more.
    pub dims: Vec<usize>,
    pub v: Vec<f64>,
    /// A text in "two" quotes.
    pub two: bool,
}
#[derive(Clone, Debug)]
pub enum Func {
    Named(String),
    /// The names it takes, its body, and what the other names meant when it was made.
    Made(Vec<String>, E, Vec<(String, V)>),
}
#[derive(Clone, Debug)]
pub enum V {
    Arr(Arr),
    Cell(Vec<usize>, Vec<V>),
    /// One structure: names in the order in which they came.
    Struct(Vec<(String, V)>),
    Fun(Rc<Func>),
}
pub type W<X = V> = Result<X, String>;
pub fn no<X>(s: impl Into<String>) -> W<X> { Err(s.into()) }

pub fn count(d: &[usize]) -> usize { d.iter().product() }
/// `2x3`
pub fn times(d: &[usize]) -> String { d.iter().map(usize::to_string).collect::<Vec<_>>().join("x") }
/// Ones at the end say nothing beyond the second.
pub fn trim(mut d: Vec<usize>) -> Vec<usize> {
    while d.len() > 2 && d.last() == Some(&1) { d.pop(); }
    while d.len() < 2 { d.push(1) }
    d
}
impl Arr {
    pub fn new(class: Class, dims: Vec<usize>, v: Vec<f64>) -> Arr { debug_assert_eq!(count(&dims), v.len()); Arr { class, dims: trim(dims), v, two: false } }
    pub fn num(x: f64) -> Arr { Arr::new(Class::Double, vec![1, 1], vec![x]) }
    pub fn row(v: Vec<f64>) -> Arr { Arr::new(Class::Double, vec![1, v.len()], v) }
    pub fn col(v: Vec<f64>) -> Arr { Arr::new(Class::Double, vec![v.len(), 1], v) }
    pub fn text(t: &str) -> Arr { let v: Vec<f64> = t.chars().map(|c| c as u32 as f64).collect(); Arr::new(Class::Char, vec![!v.is_empty() as usize, v.len()], v) }
    pub fn rows(&self) -> usize { self.dims[0] }
    /// All behind the first as one.
    pub fn cols(&self) -> usize { count(&self.dims[1..]) }
    pub fn at(&self, i: usize, j: usize) -> f64 { self.v[i + j * self.dims[0]] }
    pub fn is_vector(&self) -> bool { self.dims.len() == 2 && (self.dims[0] == 1 || self.dims[1] == 1) }
    pub fn turned(&self) -> Arr {
        let (r, c) = (self.dims[0], self.cols());
        Arr { dims: vec![c, r], v: (0..r).flat_map(|i| (0..c).map(move |j| (i, j))).map(|(i, j)| self.at(i, j)).collect(), ..self.clone() }
    }
    pub fn map(&self, f: impl Fn(f64) -> f64) -> Arr { Arr { v: self.v.iter().map(|x| f(*x)).collect(), ..self.clone() } }
    pub fn with(mut self, c: Class) -> Arr { if c != self.class { self.v.iter_mut().for_each(|x| *x = c.keep(*x)); self.class = c; self.two = false } self }
    /// The rows of letters as texts.
    pub fn lines(&self) -> Vec<String> { (0..self.rows()).map(|i| (0..self.cols()).map(|j| char::from_u32(self.at(i, j) as u32).unwrap_or('\u{fffd}')).collect()).collect() }
    /// The dimension along which `sum` and its like go: the first that is not one.
    pub fn along(&self) -> usize { self.dims.iter().position(|d| *d != 1).unwrap_or(0) }
}
impl V {
    pub fn num(x: f64) -> V { V::Arr(Arr::num(x)) }
    pub fn truth(b: bool) -> V { V::Arr(Arr::new(Class::Logical, vec![1, 1], vec![b as u8 as f64])) }
    pub fn text(t: &str) -> V { V::Arr(Arr::text(t)) }
    pub fn dims(&self) -> Vec<usize> { match self { V::Arr(a) => a.dims.clone(), V::Cell(d, _) => d.clone(), _ => vec![1, 1] } }
    pub fn class(&self) -> String { match self { V::Arr(a) if a.two => "string".into(), V::Arr(a) => a.class.name(), V::Cell(..) => "cell".into(), V::Struct(_) => "struct".into(), V::Fun(_) => "function_handle".into() } }
    pub fn is_text(&self) -> bool { matches!(self, V::Arr(a) if a.class == Class::Char) }
    /// What it costs to keep.
    pub fn weight(&self) -> usize { match self { V::Arr(a) => a.v.len() + 4, V::Cell(_, v) => v.iter().map(V::weight).sum::<usize>() + 4, V::Struct(v) => v.iter().map(|f| f.1.weight()).sum::<usize>() + 4, V::Fun(_) => 8 } }
    pub fn arr(&self) -> W<&Arr> { match self { V::Arr(a) => Ok(a), o => no(format!("A number or an array is needed here, and this is a {}", o.class())) } }
    pub fn scalar(&self) -> W<f64> { let a = self.arr()?; if a.v.len() == 1 { Ok(a.v[0]) } else { no(format!("One number is needed here, and this has the size {}", times(&a.dims))) } }
    pub fn whole(&self) -> W<usize> {
        let x = self.scalar()?;
        if x < 0.0 { return Ok(0) }
        if x.fract() != 0.0 || x > 1e9 { return no(format!("A whole number is needed here, and not {x}")) }
        Ok(x as usize)
    }
    pub fn string(&self) -> W<String> {
        match self { V::Arr(a) if a.class == Class::Char && a.rows() <= 1 => Ok(a.v.iter().map(|x| char::from_u32(*x as u32).unwrap_or('\u{fffd}')).collect()), o => no(format!("A text is needed here, and this is a {} of the size {}", o.class(), times(&o.dims()))) }
    }
    /// What `if` and `while` see: true if there is something and nothing in it is 0.
    pub fn holds(&self) -> W<bool> { let a = self.arr()?; if a.v.iter().any(|x| x.is_nan()) { return no("NaN is neither true nor false") } Ok(!a.v.is_empty() && a.v.iter().all(|x| *x != 0.0)) }
    pub fn is_empty(&self) -> bool { count(&self.dims()) == 0 }
}
/// The same shape and the same values, whatever the class. NaN is equal to nothing.
pub fn same(a: &V, b: &V) -> bool {
    match (a, b) {
        (V::Arr(a), V::Arr(b)) => a.dims == b.dims && a.v == b.v,
        (V::Cell(d, a), V::Cell(e, b)) => d == e && a.iter().zip(b).all(|(a, b)| same(a, b)),
        (V::Struct(a), V::Struct(b)) => a.len() == b.len() && a.iter().all(|(n, x)| b.iter().any(|(m, y)| n == m && same(x, y))),
        (V::Fun(a), V::Fun(b)) => Rc::ptr_eq(a, b),
        _ => false,
    }
}

// ---------- calculating place by place ----------

/// What comes out of two classes: whole numbers win, then single; letters and truths count as numbers.
pub fn joined(a: Class, b: Class) -> W<Class> {
    use Class::*;
    Ok(match (a, b) { (Int(..), Int(..)) if a != b => return no(format!("{} and {} cannot be calculated with each other: convert one of them", a.name(), b.name())), (Int(..), _) => a, (_, Int(..)) => b, (Single, _) | (_, Single) => Single, _ => Double })
}
/// The size of two arrays together: where one has 1, it is repeated.
pub fn spread(a: &[usize], b: &[usize]) -> W<Vec<usize>> {
    let n = a.len().max(b.len());
    (0..n).map(|k| match (*a.get(k).unwrap_or(&1), *b.get(k).unwrap_or(&1)) { (x, y) if x == y => Ok(x), (1, y) => Ok(y), (x, 1) => Ok(x), _ => no(format!("The sizes {} and {} do not fit together", times(a), times(b))) }).collect()
}
pub fn each(a: &Arr, b: &Arr, f: impl Fn(f64, f64) -> f64) -> W<Arr> {
    if a.dims == b.dims { return Ok(Arr::new(a.class, a.dims.clone(), a.v.iter().zip(&b.v).map(|(x, y)| f(*x, *y)).collect())) }
    if b.v.len() == 1 { let y = b.v[0]; return Ok(Arr::new(a.class, a.dims.clone(), a.v.iter().map(|x| f(*x, y)).collect())) }
    if a.v.len() == 1 { let x = a.v[0]; return Ok(Arr::new(b.class, b.dims.clone(), b.v.iter().map(|y| f(x, *y)).collect())) }
    let d = spread(&a.dims, &b.dims)?;
    let step = |x: &[usize]| { let mut s = 1; (0..d.len()).map(|k| { let n = *x.get(k).unwrap_or(&1); let r = if n == 1 { 0 } else { s }; s *= n; r }).collect::<Vec<_>>() };
    let (p, q) = (step(&a.dims), step(&b.dims));
    let mut at = vec![0; d.len()];
    let n = count(&d);
    if n > crate::MOST { return no(crate::BIG) }
    let mut v = Vec::with_capacity(n);
    for _ in 0..n {
        let i: usize = at.iter().zip(&p).map(|(a, s)| a * s).sum();
        let j: usize = at.iter().zip(&q).map(|(a, s)| a * s).sum();
        v.push(f(a.v[i], b.v[j]));
        for k in 0..d.len() { at[k] += 1; if at[k] < d[k] { break } at[k] = 0 }
    }
    Ok(Arr::new(a.class, d, v))
}
pub fn power(x: f64, y: f64) -> f64 { if y == 2.0 { x * x } else { x.powf(y) } }
/// `mod` has the sign of the second, and gives the first where the second is 0.
/// What is left of x, with its sign. 0.1 goes into 0.3 three times, although the machine numbers miss it by a hair: MATLAB and Octave say so too.
pub fn rest(x: f64, y: f64) -> f64 {
    let q = x / y;
    if y.fract() != 0.0 && q.round() != 0.0 && ((q - q.round()) / q.round()).abs() < f64::EPSILON { 0.0 } else { x % y }
}
pub fn modulo(x: f64, y: f64) -> f64 {
    if y == 0.0 { return x }
    let r = rest(x, y);
    if r != 0.0 && (r < 0.0) != (y < 0.0) { r + y } else if r == 0.0 { 0.0 } else { r }
}
pub fn bin(o: &str, a: &Arr, b: &Arr) -> W<Arr> {
    use Class::*;
    let c = joined(a.class, b.class);
    let compare = |f: fn(f64, f64) -> bool| Ok(Arr { class: Logical, two: false, ..each(a, b, |x, y| f(x, y) as u8 as f64)? });
    let make = |f: fn(f64, f64) -> f64| {
        let c = c.clone()?;
        let mut r = each(a, b, f)?;
        r.class = c;
        r.two = false;
        if matches!(c, Int(..) | Single) { r.v.iter_mut().for_each(|x| *x = c.keep(*x)) }
        if matches!(c, Int(64, _)) && r.v.iter().any(|x| x.abs() > 9007199254740992.0) { return no("Whole numbers of 64 bits are kept here only up to 9007199254740992") }
        Ok(r)
    };
    match o {
        "+" => make(|x, y| x + y), "-" => make(|x, y| x - y), ".*" => make(|x, y| x * y), "./" => make(|x, y| x / y), ".\\" => make(|x, y| y / x),
        ".^" => {
            if a.v.iter().any(|x| *x < 0.0) && b.v.iter().any(|y| y.fract() != 0.0 && y.is_finite()) { return no("A root of a negative number is complex, and complex numbers are not here yet") }
            make(power)
        }
        "==" => compare(|x, y| x == y), "~=" => compare(|x, y| x != y), "<" => compare(|x, y| x < y), ">" => compare(|x, y| x > y), "<=" => compare(|x, y| x <= y), ">=" => compare(|x, y| x >= y),
        "&" | "|" => {
            if a.v.iter().chain(&b.v).any(|x| x.is_nan()) { return no("NaN is neither true nor false") }
            if o == "&" { compare(|x, y| x != 0.0 && y != 0.0) } else { compare(|x, y| x != 0.0 || y != 0.0) }
        }
        _ => no(format!("The sign {o} is not known")),
    }
}

// ---------- parts of arrays ----------

/// A place in brackets.
#[derive(Clone, Debug)]
pub enum At {
    All,
    /// Counted from 0, with the size of what stood there; a mask is these places already.
    These(Vec<usize>, Vec<usize>),
}
impl At {
    pub fn of(v: &V) -> W<At> {
        let a = v.arr()?;
        if a.class == Class::Logical {
            let p: Vec<usize> = a.v.iter().enumerate().filter(|x| *x.1 != 0.0).map(|x| x.0).collect();
            // A mask in a row chooses a row, any other a column
            let d = if a.dims.len() == 2 && a.dims[0] == 1 { vec![1, p.len()] } else { vec![p.len(), 1] };
            return Ok(At::These(p, d));
        }
        let p = a.v.iter().map(|x| if x.fract() != 0.0 || !x.is_finite() { no(format!("A place has to be a whole number, and not {x}")) } else if *x < 1.0 { no(format!("Places are counted from 1, so there is none with the number {x}")) } else if *x > 1e9 { no(crate::BIG) } else { Ok(*x as usize - 1) }).collect::<W<Vec<_>>>()?;
        Ok(At::These(p, a.dims.clone()))
    }
    fn list(&self, n: usize) -> Vec<usize> { match self { At::All => (0..n).collect(), At::These(p, _) => p.clone() } }
    fn most(&self) -> usize { match self { At::All => 0, At::These(p, _) => p.iter().map(|p| p + 1).max().unwrap_or(0) } }
}
/// The dimensions as so many places see them: the last one takes all that are left.
pub fn folded(d: &[usize], n: usize) -> Vec<usize> {
    if n >= d.len() { return d.iter().copied().chain(std::iter::repeat(1)).take(n).collect() }
    let mut r = d[..n].to_vec();
    r[n - 1] = count(&d[n - 1..]);
    r
}
/// Which elements, in the order of the result, and its size.
pub fn places(d: &[usize], at: &[At]) -> W<(Vec<usize>, Vec<usize>)> {
    let e = folded(d, at.len());
    let outside = |k: usize, m: usize| no(if at.len() == 2 { format!("There is no {} {m}: the array has the size {}", if k == 0 { "row" } else { "column" }, times(d)) } else { format!("There is no place {m}: the array has the size {}", times(d)) });
    for (k, a) in at.iter().enumerate() { if a.most() > e[k] { return outside(k, a.most()) } }
    if let [a] = at {
        let p = a.list(e[0]);
        let shape = match a {
            At::All => vec![p.len(), 1],
            // A vector in a vector keeps the way in which the array lies
            At::These(_, s) if s.len() == 2 && (s[0] == 1 || s[1] == 1) && d.len() == 2 && (d[0] == 1) != (d[1] == 1) && s[0] * s[1] != 1 => if d[0] == 1 { vec![1, p.len()] } else { vec![p.len(), 1] },
            At::These(_, s) => s.clone(),
        };
        return Ok((p, shape));
    }
    let l: Vec<Vec<usize>> = at.iter().zip(&e).map(|(a, n)| a.list(*n)).collect();
    let n = l.iter().try_fold(1usize, |n, l| n.checked_mul(l.len())).filter(|n| *n <= crate::MOST);
    let Some(n) = n else { return no(crate::BIG) };
    let mut p = Vec::with_capacity(n);
    let mut c = vec![0; l.len()];
    for _ in 0..n {
        let (mut i, mut s) = (0, 1);
        for k in 0..l.len() { i += l[k][c[k]] * s; s *= e[k] }
        p.push(i);
        for k in 0..l.len() { c[k] += 1; if c[k] < l[k].len() { break } c[k] = 0 }
    }
    Ok((p, l.iter().map(Vec::len).collect()))
}
/// The array grown so that these places are there, filled up with `zero`.
fn grown<X: Clone>(d: &mut Vec<usize>, v: &mut Vec<X>, at: &[At], zero: &X, new: &[usize]) -> W<()> {
    let empty = count(d) == 0;
    let want: Vec<usize> = if let [a] = at {
        let m = a.most();
        if m <= v.len() { return Ok(()) }
        // Something new lies as a row, a column stays one
        if empty && (d[0] == 0 || d[0] == 1) || d.len() == 2 && d[0] == 1 { vec![1, m] } else if d.len() == 2 && d[1] == 1 { vec![m, 1] } else { return no(format!("An array of the size {} cannot grow with one place: say in which row and column", times(d))) }
    } else {
        // a(:, 1) = [1; 2; 3] on something new takes its size from what comes
        let mut from = new.iter().filter(|n| **n != 1);
        let e = folded(d, at.len());
        let fresh: Vec<usize> = at.iter().enumerate().map(|(k, a)| match a { At::All if empty && e[k] == 0 => from.next().copied().unwrap_or(1), At::All => e[k], a => { if empty && matches!(a, At::These(p, _) if p.len() > 1) { from.next(); } a.most().max(e[k]) } }).collect();
        if at.len() < d.len() { if fresh.iter().zip(&e).all(|(a, b)| a <= b) { return Ok(()) } return no("This array has more dimensions than places in the brackets, so it cannot grow here") }
        fresh
    };
    let old = folded(d, want.len());
    if want == old { return Ok(()) }
    let Some(n) = want.iter().try_fold(1usize, |n, l| n.checked_mul(*l)).filter(|n| *n <= crate::MOST) else { return no(crate::BIG) };
    let mut w = vec![zero.clone(); n];
    let mut c = vec![0; want.len()];
    for x in v.iter() {
        let (mut i, mut s) = (0, 1);
        for k in 0..want.len() { i += c[k] * s; s *= want[k] }
        w[i] = x.clone();
        for k in 0..want.len() { c[k] += 1; if c[k] < old[k] { break } c[k] = 0 }
    }
    *d = trim(want);
    *v = w;
    Ok(())
}
/// `a(places) = new`
pub fn put<X: Clone>(d: &mut Vec<usize>, v: &mut Vec<X>, at: &[At], nd: &[usize], new: &[X], zero: &X) -> W<()> {
    if at.is_empty() { return no("There is no place in the brackets") }
    grown(d, v, at, zero, nd)?;
    let (p, shape) = places(d, at)?;
    if new.len() == 1 { p.iter().for_each(|i| v[*i] = new[0].clone()); return Ok(()) }
    let solid = |d: &[usize]| d.iter().copied().filter(|n| *n != 1).collect::<Vec<_>>();
    if p.len() != new.len() || at.len() > 1 && solid(&shape) != solid(nd) { return no(format!("There are {} places on the left ({}) and {} values on the right ({})", p.len(), times(&shape), new.len(), times(nd))) }
    p.iter().zip(new).for_each(|(i, x)| v[*i] = x.clone());
    Ok(())
}
/// `a(places) = []`
pub fn cut<X: Clone>(d: &mut Vec<usize>, v: &mut Vec<X>, at: &[At]) -> W<()> {
    let e = folded(d, at.len());
    if let [a] = at {
                if a.most() > v.len() { return no(format!("There is no place {}: the array has the size {}", a.most(), times(d))) }
        let mut stays = vec![true; v.len()];
        a.list(v.len()).into_iter().for_each(|i| stays[i] = false);
        let left: Vec<X> = v.iter().zip(stays).filter(|x| x.1).map(|x| x.0.clone()).collect();
        *d = if d.len() == 2 && d[1] == 1 && d[0] != 1 { vec![left.len(), 1] } else { vec![1, left.len()] };
        *v = left;
        return Ok(());
    }
    let open: Vec<usize> = (0..at.len()).filter(|k| !matches!(&at[*k], At::All) && { let mut l = at[*k].list(e[*k]); l.sort_unstable(); l.dedup(); l.len() != e[*k] || at.iter().all(|a| !matches!(a, At::All)) }).collect();
    let k = match &open[..] { [k] => *k, [] => at.iter().position(|a| !matches!(a, At::All)).unwrap_or(0), _ => return no("Only whole rows or whole columns can be taken out: write a(2, :) = []") };
    if at[k].most() > e[k] { return no(format!("There is no place {}: the array has the size {}", at[k].most(), times(d))) }
    let mut stays = vec![true; e[k]];
    at[k].list(e[k]).into_iter().for_each(|i| stays[i] = false);
    let keep: Vec<usize> = (0..e[k]).filter(|i| stays[*i]).collect();
    let mut all = vec![At::All; at.len()];
    all[k] = At::These(keep.clone(), vec![1, keep.len()]);
    let (p, shape) = places(&e, &all)?;
    *v = p.iter().map(|i| v[*i].clone()).collect();
    *d = trim(shape);
    Ok(())
}
/// Things put side by side along one dimension.
pub fn join(k: usize, parts: Vec<Arr>) -> W<Arr> {
    // [] adds nothing
    let some: Vec<Arr> = { let v: Vec<Arr> = parts.iter().filter(|a| a.dims != [0, 0]).cloned().collect(); if v.is_empty() { parts.into_iter().take(1).collect() } else { v } };
    let Some(first) = some.first() else { return Ok(Arr::new(Class::Double, vec![0, 0], vec![])) };
    if some.len() == 1 { return Ok(first.clone()) }
    let class = some.iter().skip(1).try_fold(first.class, |c, a| Ok::<_, String>(match (c, a.class) { (Class::Char, _) | (_, Class::Char) => Class::Char, (Class::Logical, Class::Logical) => Class::Logical, (Class::Int(..), _) => c, (x, y) => joined(x, y)? }))?;
    let n = some.iter().map(|a| a.dims.len()).max().unwrap_or(2).max(k + 1);
    let size = |a: &Arr| folded(&a.dims, n);
    let mut d = size(first);
    d[k] = 0;
    for a in &some {
        let e = size(a);
        if (0..n).any(|j| j != k && e[j] != d[j]) { return no(format!("Parts of the sizes {} and {} cannot stand {}", times(&first.dims), times(&a.dims), if k == 0 { "below each other" } else { "side by side" })) }
        d[k] += e[k];
    }
    let inner: usize = d[..k].iter().product();
    let outer: usize = d[k + 1..].iter().product();
    let mut v = Vec::with_capacity(count(&d));
    for o in 0..outer { for a in &some { let m = inner * size(a)[k]; v.extend(a.v[o * m..(o + 1) * m].iter().map(|x| class.keep(*x))) } }
    Ok(Arr { two: some.iter().all(|a| a.two), ..Arr::new(class, d, v) })
}
