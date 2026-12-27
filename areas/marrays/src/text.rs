//! Numbers as text: what is shown, `disp`, `num2str`, `sprintf`.
use crate::value::*;

/// Places behind the point: 4, or after `format long` as many as the class has.
fn places(c: Class, long: bool) -> usize { if !long { 4 } else if c == Class::Single { 7 } else { 15 } }
/// One number with so many places behind the point.
fn one(x: f64, n: usize) -> String {
    if x.is_nan() { return "NaN".into() }
    if x.is_infinite() { return if x > 0.0 { "Inf".into() } else { "-Inf".into() } }
    if x.fract() == 0.0 && x.abs() < 1e10 { return format!("{}", x + 0.0) }
    let a = x.abs();
    if (1e-3..1e3).contains(&a) {
        let d = if n == 15 { a.log10().floor().max(0.0) as usize } else { 0 }; format!("{x:.*}", n - d)
    } else { power_of_ten(x, n, 'e') }
}
/// 1.2346e+05, with two digits at least in the exponent.
fn power_of_ten(x: f64, n: usize, e: char) -> String {
    let t = format!("{x:.n$e}");
    let (m, p) = t.split_once('e').unwrap_or((&t, "0"));
    let p: i32 = p.parse().unwrap_or(0);
    format!("{m}{e}{}{:02}", if p < 0 { '-' } else { '+' }, p.abs())
}
/// The rows of a matrix with columns of the same width.
fn grid(a: &Arr, long: bool) -> String {
    let n = places(a.class, long);
    let fine = || a.v.iter().map(|x| x.abs()).filter(|x| x.is_finite() && *x > 0.0);
    let whole = a.v.iter().all(|x| !x.is_finite() || x.fract() == 0.0 && x.abs() < 1e10);
    // Four places are enough for all, or each number has its own five digits: none is shown as 0 that is not
    let even = fine().all(|x| (if n == 15 { 0.1 } else { 1e-2 }..1e3).contains(&x));
    let t: Vec<String> = a.v.iter().map(|x| if !x.is_finite() || whole || *x == 0.0 { one(*x, n) } else if even { format!("{x:.*}", n.min(13)) } else { general(*x, n + 1, false, false) }).collect();
    let w = t.iter().map(String::len).max().unwrap_or(0) + 3;
    let mut s = String::new();
    for i in 0..a.rows() { s.push_str(&(0..a.cols()).map(|j| format!("{:>w$}", t[i + j * a.rows()])).collect::<String>()); s.push('\n') }
    s
}
/// Without a name, as `disp` does it.
pub fn plain(v: &V, long: bool) -> String {
    match v {
        V::Arr(a) if a.class == Class::Char => a.lines().iter().map(|l| format!("{l}\n")).collect::<String>() + if a.rows() == 0 { "\n" } else { "" },
        V::Arr(a) if a.v.len() == 1 => one(a.v[0], places(a.class, long)) + "\n",
        V::Arr(a) if a.v.is_empty() => if a.dims == [0, 0] { "\n".into() } else { format!("   []({})\n", times(&a.dims)) },
        V::Arr(a) if a.dims.len() > 2 => pages(a).into_iter().map(|(n, p)| format!("({n}) =\n{}", grid(&p, long))).collect(),
        V::Arr(a) => grid(a, long),
        V::Cell(d, c) => if c.is_empty() { format!("   {{}}({})\n", times(d)) } else { (0..d[0]).map(|i| (0..count(&d[1..])).map(|j| format!("    {}", brief(&c[i + j * d[0]]))).collect::<String>() + "\n").collect() },
        V::Struct(f) => f.iter().map(|(n, v)| format!("    {n}: {}\n", brief(v))).collect(),
        V::Fun(f) => match &**f { Func::Named(n) => format!("    @{n}\n"), Func::Made(p, b, _) => format!("    @({}) {}\n", p.join(","), source(b)) },
    }
}
/// `(:,:,2)` and the page.
fn pages(a: &Arr) -> Vec<(String, Arr)> {
    let n = a.dims[0] * a.dims[1];
    (0..count(&a.dims[2..])).map(|k| {
        let mut r = k;
        let at: Vec<String> = a.dims[2..].iter().map(|d| { let i = r % d; r /= d; (i + 1).to_string() }).collect();
        (format!(":,:,{}", at.join(",")), Arr::new(a.class, a.dims[..2].to_vec(), a.v[k * n..(k + 1) * n].to_vec()))
    }).collect()
}
/// In a cell or a structure: the value if it is short, else its size.
fn brief(v: &V) -> String {
    match v {
        V::Arr(a) if a.class == Class::Char && a.rows() <= 1 => format!("'{}'", v.string().unwrap_or_default()),
        V::Arr(a) if a.v.len() == 1 => format!("[{}]", one(a.v[0], 4)),
        V::Arr(a) if a.v.is_empty() => if a.dims == [0, 0] { "[]".into() } else { format!("[]({})", times(&a.dims)) },
        V::Arr(a) if a.rows() == 1 && a.v.len() < 8 => format!("[{}]", a.v.iter().map(|x| one(*x, 4)).collect::<Vec<_>>().join(" ")),
        V::Fun(_) => plain(v, false).trim().into(),
        o => if matches!(o, V::Cell(..)) { format!("{{{} cell}}", times(&o.dims())) } else { format!("[{} {}]", times(&o.dims()), o.class()) },
    }
}
/// With its name: `x = 5`, and an array below its name.
pub fn named(n: &str, v: &V, long: bool) -> String {
    match v {
        V::Arr(a) if a.class == Class::Char && a.rows() <= 1 => { let q = if a.two { '"' } else { '\'' }; format!("{n} = {q}{}{q}\n", v.string().unwrap_or_default()) }
        V::Arr(a) if a.v.len() == 1 => format!("{n} = {}\n", one(a.v[0], places(a.class, long))),
        V::Arr(a) if a.v.is_empty() => format!("{n} = []{}\n", if a.dims == [0, 0] { String::new() } else { format!("({})", times(&a.dims)) }),
        V::Arr(a) if a.dims.len() > 2 => pages(a).into_iter().map(|(p, x)| format!("{n}({p}) =\n{}", grid(&x, long))).collect(),
        V::Cell(d, c) if c.is_empty() => format!("{n} = {{}}({})\n", times(d)),
        V::Fun(_) => format!("{n} = {}\n", plain(v, long).trim()),
        _ => format!("{n} =\n{}", plain(v, long)),
    }
}
/// A function as it could have been typed.
pub fn source(e: &crate::syntax::E) -> String {
    use crate::syntax::E::*;
    let list = |v: &[crate::syntax::E]| v.iter().map(source).collect::<Vec<_>>().join(",");
    let rows = |r: &[Vec<crate::syntax::E>]| r.iter().map(|r| list(r)).collect::<Vec<_>>().join(";");
    let inner = |e: &crate::syntax::E| if matches!(e, Bin(..) | Un(..) | Range(..)) { format!("({})", source(e)) } else { source(e) };
    match e {
        Num(x) => format!("{x}"), Text(t, two) => if *two { format!("\"{t}\"") } else { format!("'{t}'") }, Name(n) => n.clone(), All => ":".into(), End => "end".into(),
        Range(a, s, b) => format!("{}:{}{}", inner(a), s.as_ref().map_or(String::new(), |s| inner(s) + ":"), inner(b)),
        Bin(o, a, b) => format!("{}{o}{}", inner(a), inner(b)), Un(o, a) => format!("{o}{}", inner(a)), Turn(a) => format!("{}'", inner(a)),
        Call(f, a) => format!("{}({})", source(f), list(a)), Inside(f, a) => format!("{}{{{}}}", source(f), list(a)), Field(s, n) => format!("{}.{n}", source(s)), Named(s, n) => format!("{}.({})", source(s), source(n)),
        Matrix(r) => format!("[{}]", rows(r)), Cells(r) => format!("{{{}}}", rows(r)), Lambda(p, b) => format!("@({}) {}", p.join(","), source(b)), Handle(n) => format!("@{n}"),
    }
}

// ---------- num2str and sprintf ----------

/// `%g`: so many digits that count, without zeros at the end.
fn general(x: f64, n: usize, alternate: bool, big: bool) -> String {
    let n = n.max(1);
    if x == 0.0 { return if x.is_sign_negative() { "-0".into() } else { "0".into() } }
    let p = format!("{x:.*e}", n - 1).split_once('e').and_then(|p| p.1.parse::<i32>().ok()).unwrap_or(0);
    let strip = |t: String| if t.contains('.') && !alternate { t.trim_end_matches('0').trim_end_matches('.').to_string() } else { t };
    if p < -4 || p >= n as i32 {
        let t = power_of_ten(x, n - 1, if big { 'E' } else { 'e' });
        let k = t.find(['e', 'E']).unwrap_or(t.len());
        strip(t[..k].to_string()) + &t[k..]
    } else { strip(format!("{x:.*}", (n as i32 - 1 - p).max(0) as usize)) }
}
pub fn number(v: &V, how: Option<&V>) -> W<String> {
    if v.is_text() { return v.string() }
    let a = v.arr()?;
    if let Some(f) = how { if f.is_text() { return format(&f.string()?, &[v.clone()]) } }
    let lines = numbers(a, match how { Some(n) => Some(n.whole()?), None => None })?;
    if lines.len() > 1 { return no("Only one row of numbers becomes a text here") }
    Ok(lines.into_iter().next().unwrap_or_default())
}
/// The rows of a matrix as texts of the same length.
pub fn numbers(a: &Arr, digits: Option<usize>) -> W<Vec<String>> {
    if a.v.is_empty() { return Ok(vec![]) }
    let most = a.v.iter().filter(|x| x.is_finite()).fold(0.0f64, |m, x| m.max(x.abs()));
    let whole = a.v.iter().all(|x| !x.is_finite() || x.fract() == 0.0);
    let size = if most > 0.0 { most.log10().floor() } else { 0.0 };
    let neg = a.v.iter().any(|x| *x < 0.0) as usize;
    let show = |x: f64, d: usize| if x.is_finite() { if whole && digits.is_none() { format!("{:.0}", x + 0.0) } else { general(x, d, false, false) } } else { one(x, 4) };
    let d = digits.unwrap_or((size as i64 + 5).clamp(5, 16) as usize);
    if a.v.len() == 1 { return Ok(vec![show(a.v[0], d)]) }
    let w = if whole && digits.is_none() { size as usize + 3 + neg } else { d + 7 + neg };
    let mut rows: Vec<String> = (0..a.rows()).map(|i| (0..a.cols()).map(|j| format!("{:>w$}", show(a.at(i, j), d))).collect()).collect();
    let lead = rows.iter().map(|r| r.len() - r.trim_start().len()).min().unwrap_or(0);
    rows.iter_mut().for_each(|r| { r.drain(..lead); });
    Ok(rows)
}
fn escapes(t: &str) -> String {
    let mut s = String::new();
    let mut c = t.chars();
    while let Some(x) = c.next() {
        if x != '\\' { s.push(x); continue }
        match c.next() { Some('n') => s.push('\n'), Some('t') => s.push('\t'), Some('r') => s.push('\r'), Some('a' | 'b' | 'f' | 'v') => {} Some('\\') => s.push('\\'), Some(o) => { s.push('\\'); s.push(o) } None => s.push('\\') }
    }
    s
}
/// `sprintf`: the format is used again as long as there are values.
pub fn format(f: &str, a: &[V]) -> W<String> {
    enum D { Num(f64), Text(String) }
    let f: Vec<char> = escapes(f).chars().collect();
    let mut data = std::collections::VecDeque::new();
    for v in a {
        match v {
            V::Arr(x) if x.class == Class::Char => data.push_back(D::Text(x.v.iter().filter_map(|c| char::from_u32(*c as u32)).collect())),
            V::Arr(x) => data.extend(x.v.iter().map(|x| D::Num(*x))),
            o => return no(format!("A {} cannot be printed like this. Take a value out of it first", o.class())),
        }
    }
    let nothing = data.is_empty();
    let mut out = String::new();
    loop {
        let mut used = false;
        let mut k = 0;
        while k < f.len() {
            if out.len() > 200_000 { return no("The text is longer than 200,000 letters") }
            if f[k] != '%' { out.push(f[k]); k += 1; continue }
            k += 1;
            if f.get(k) == Some(&'%') { out.push('%'); k += 1; continue }
            let (mut minus, mut plus, mut zero, mut space, mut alt) = (false, false, false, false, false);
            while let Some(c) = f.get(k) { match c { '-' => minus = true, '+' => plus = true, '0' => zero = true, ' ' => space = true, '#' => alt = true, _ => break } k += 1 }
            let size = |k: &mut usize, data: &mut std::collections::VecDeque<D>| -> W<Option<usize>> {
                if f.get(*k) == Some(&'*') { *k += 1; return match data.pop_front() { Some(D::Num(x)) if x.fract() == 0.0 && (0.0..1000.0).contains(&x) => Ok(Some(x as usize)), _ => no("The * in the format needs a whole number") } }
                let s = *k;
                while f.get(*k).is_some_and(char::is_ascii_digit) { *k += 1 }
                if s == *k { return Ok(None) }
                match f[s..*k].iter().collect::<String>().parse::<usize>() { Ok(n) if n < 1000 => Ok(Some(n)), _ => no("The format asks for more than 1000 places") }
            };
            let width = size(&mut k, &mut data)?;
            let digits = if f.get(k) == Some(&'.') { k += 1; Some(size(&mut k, &mut data)?.unwrap_or(0)) } else { None };
            while matches!(f.get(k), Some('l' | 'h')) { k += 1 }
            let Some(c) = f.get(k).copied() else { return no("The format ends with an unfinished %") };
            k += 1;
            if !"diufFeEgGscxXo".contains(c) { return no(format!("The format has %{c}, which is not known. Known are %d %i %u %f %e %g %s %c %x %o and %%")) }
            // Letters where a number is wanted: their codes, one after the other
            if !matches!(c, 's' | 'c') { if let Some(D::Text(_)) = data.front() { if let Some(D::Text(t)) = data.pop_front() { for x in t.chars().rev() { data.push_front(D::Num(x as u32 as f64)) } } } }
            if c == 'c' { if let Some(D::Text(t)) = data.front() { if t.chars().count() > 1 { let t = t.clone(); data.pop_front(); for x in t.chars().rev() { data.push_front(D::Text(x.into())) } } } }
            used |= !data.is_empty();
            let t = match data.pop_front() {
                // The values are used up: the text ends here. Where there were none, the rest of the format is printed
                None => { if !nothing { return Ok(out) } String::new() }
                Some(D::Text(t)) => match digits { Some(n) => t.chars().take(n).collect(), None => t },
                Some(D::Num(x)) => {
                    let whole = x.fract() == 0.0;
                    let t = match c {
                        _ if !x.is_finite() => one(x, 4),
                        's' | 'c' if whole && (0.0..1114112.0).contains(&x) => char::from_u32(x as u32).map_or(String::new(), String::from),
                        's' | 'c' => general(x, 5, false, false),
                        'd' | 'i' | 'u' if whole => { let t = format!("{:.0}", x.abs()); let t = match digits { Some(n) if t.len() < n => "0".repeat(n - t.len()) + &t, _ => t }; if x < 0.0 { format!("-{t}") } else { t } }
                        'x' if whole && x >= 0.0 => format!("{:x}", x as u64), 'X' if whole && x >= 0.0 => format!("{:X}", x as u64), 'o' if whole && x >= 0.0 => format!("{:o}", x as u64),
                        'f' | 'F' => format!("{x:.*}", digits.unwrap_or(6)),
                        'g' | 'G' => general(x, digits.unwrap_or(6), alt, c == 'G'),
                        // A number with a fraction where a whole one is expected
                        _ => power_of_ten(x, digits.unwrap_or(6), if c == 'E' { 'E' } else { 'e' }),
                    };
                    let numeric = !matches!(c, 's' | 'c');
                    let t = if numeric && plus && x >= 0.0 { format!("+{t}") } else if numeric && space && x >= 0.0 { format!(" {t}") } else { t };
                    match width { Some(w) if zero && !minus && numeric && x.is_finite() && t.len() < w => { let s = t.starts_with(['-', '+', ' ']) as usize; format!("{}{}{}", &t[..s], "0".repeat(w - t.len()), &t[s..]) } _ => t }
                }
            };
            let n = t.chars().count();
            let pad = " ".repeat(width.unwrap_or(0).saturating_sub(n));
            if minus { out.push_str(&t); out.push_str(&pad) } else { out.push_str(&pad); out.push_str(&t) }
        }
        // A format without places for values is used once
        if data.is_empty() || !used { return Ok(out) }
    }
}
/// `[1 2;3 4]`, so that it can be typed again.
pub fn matrix(a: &Arr, n: usize) -> String {
    let show = |x: f64| if a.class == Class::Logical { if x != 0.0 { "true".into() } else { "false".into() } } else if x.is_finite() { general(x, n, false, false) } else { one(x, 4) };
    if a.class == Class::Char { return format!("'{}'", a.lines().join("")) }
    if a.v.len() == 1 { return show(a.v[0]) }
    format!("[{}]", (0..a.rows()).map(|i| (0..a.cols()).map(|j| show(a.at(i, j))).collect::<Vec<_>>().join(" ")).collect::<Vec<_>>().join(";"))
}
