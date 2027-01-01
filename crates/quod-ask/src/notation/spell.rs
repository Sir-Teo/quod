//! What is written in another way and means what other programs write too: the name of a module in front, an arrow for an equals sign,
//! three dots in brackets, a semicolon between the values of a function. The text goes on with the signs that `tree` knows.

/// The text with the usual signs, if it had others.
pub(super) fn usual(raw: &str) -> Option<String> {
    let all: [fn(&str) -> Option<String>; 15] = [sums, digits, maps, modules, arrows, vectors, named, indices, dots, semicolons, domain, dollar, ode, choice, builder];
    let mut t = raw.to_string();
    for f in all { if let Some(x) = f(&t) { t = x } }
    (t != raw).then_some(t)
}
fn word(c: char) -> bool { c.is_alphanumeric() || c == '_' }
/// The place of the bracket that closes the one at `k`.
fn closing(t: &str, k: usize) -> Option<usize> {
    let mut d = 0;
    for (i, c) in t[k..].char_indices() {
        match c { '(' | '[' | '{' => d += 1, ')' | ']' | '}' => { d -= 1; if d == 0 { return Some(k + i) } } _ => {} }
    }
    None
}
/// `Σ_{k=1}^{5} k` and `sum_(k=1)^5 k`: a sum as it is typeset.
fn sums(raw: &str) -> Option<String> {
    let (k, w, name) = [("Σ_", "sum"), ("∑_", "sum"), ("∏_", "prod"), ("Π_", "prod"), ("sum_", "sum"), ("prod_", "prod")].into_iter().find_map(|(w, n)| raw.find(w).filter(|k| !raw[..*k].ends_with(|c: char| word(c) || c == '\\')).map(|k| (k, w, n)))?;
    let open = k + w.len();
    if !raw[open..].starts_with(['(', '{']) { return None }
    let end = closing(raw, open)?;
    let (from, rest) = (&raw[open + 1..end], raw[end + 1..].trim_start().strip_prefix('^')?);
    if !from.contains('=') { return None }
    let (to, rest) = if rest.starts_with(['(', '{']) { let e = closing(rest, 0)?; (&rest[1..e], &rest[e + 1..]) } else { let e = rest.find(|c: char| !c.is_alphanumeric()).unwrap_or(rest.len()); rest.split_at(e) };
    Some(format!("{}\\{name}_{{{from}}}^{{{to}}} {}", &raw[..k], rest.trim_start()))
}
/// 1_000_000 of Python
fn digits(raw: &str) -> Option<String> {
    let b = raw.as_bytes();
    let digit = |k: Option<&u8>| k.is_some_and(u8::is_ascii_digit);
    let three = |k: usize| (1..4).all(|i| digit(b.get(k + i))) && !digit(b.get(k + 4));
    let t: String = raw.char_indices().filter(|(k, c)| !(*c == '_' && *k > 0 && digit(b.get(k - 1)) && three(*k))).map(|x| x.1).collect();
    (t != raw).then_some(t)
}
/// `f: x -> x^2`
fn maps(raw: &str) -> Option<String> {
    let (f, r) = raw.split_once(':')?;
    let (x, e) = r.split_once("->").or_else(|| r.split_once('↦')).or_else(|| r.split_once('→'))?;
    let (f, x) = (f.trim(), x.trim());
    (f.len() == 1 && x.len() == 1 && [f, x].iter().all(|w| w.starts_with(|c: char| c.is_ascii_lowercase())) && !e.contains([',', ';', '>', ':'])).then(|| format!("{f}({x}) = {}", e.trim()))
}
/// sympy.factor(...), math.sqrt(...), np.linalg.inv(...): the module says only where the name lives.
fn modules(raw: &str) -> Option<String> {
    const M: &[(&str, &str)] = &[("np.linalg.", "np."), ("numpy.linalg.", "np."), ("scipy.linalg.", "np."), ("numpy.", "np."), ("math.", ""), ("Math.", ""), ("cmath.", ""), ("sympy.", ""), ("sp.", ""), ("statistics.", ""), ("console.log", "print")];
    let mut t = String::new();
    let mut rest = raw;
    while !rest.is_empty() {
        let fresh = t.chars().last().is_none_or(|c| !word(c) && c != '.');
        let hit = M.iter().find(|(m, _)| fresh && rest.strip_prefix(m).is_some_and(|r| {
            if !m.ends_with('.') { return r.starts_with('(') }
            let n = r.find(|c: char| !word(c) && c != '.').unwrap_or(r.len());
            n > 0 && r.starts_with(char::is_alphabetic) && (r[n..].starts_with('(') || matches!(&r[..n], "pi" | "e" | "PI" | "E"))
        }));
        if let Some((m, to)) = hit {
            t += to;
            rest = &rest[m.len()..];
            for c in ["PI", "E"] { if let Some(r) = rest.strip_prefix(c).filter(|r| *m == "Math." && !r.starts_with(word)) { t += &c.to_lowercase(); rest = r } }
        } else {
            let c = rest.chars().next()?;
            t.push(c);
            rest = &rest[c.len_utf8()..];
        }
    }
    (t != raw).then_some(t)
}
/// `x <- c(1, 2, 3)`: a value for a name in R.
fn arrows(raw: &str) -> Option<String> {
    let mut hit = false;
    let parts: Vec<String> = raw.split_inclusive([';', '\n']).map(|p| match p.split_once(" <- ") {
        Some((n, v)) if !n.trim().is_empty() && n.trim().starts_with(char::is_alphabetic) && n.trim().chars().all(|c| word(c) || c == '.') => { hit = true; format!("{n} = {v}") }
        _ => p.to_string(),
    }).collect();
    hit.then(|| parts.concat())
}
/// `c(2, 4, 9)` of R is a list. With two values alone it may be meant as a number of choices.
fn vectors(raw: &str) -> Option<String> {
    let mut t = raw.to_string();
    let mut from = 0;
    while let Some(k) = t[from..].find("c(").map(|k| k + from) {
        from = k + 2;
        if t[..k].ends_with(|c: char| word(c) || c == '.') { continue }
        let end = closing(&t, k + 1)?;
        let inner = t[k + 2..end].to_string();
        if inner.trim().is_empty() || inner.contains('=') || inner.matches(',').count() < 2 && k == 0 && end + 1 == t.len() || t[..k].trim_end().ends_with(|c: char| c.is_ascii_digit() || c == ')') { continue }
        t = format!("{}[{inner}]{}", &t[..k], &t[end + 1..]);
    }
    (t != raw).then_some(t)
}
/// `L = [1, 2, 3], mean(L)`: a comma behind the list, and something asked about it.
fn named(raw: &str) -> Option<String> {
    let mut t = raw.to_string();
    let mut at = 0;
    let mut n = 0;
    while let Some((name, rest)) = t[at..].split_once('=') {
        let (w, r) = (name.trim().to_string(), rest.trim_start());
        if w.is_empty() || !w.chars().all(word) || !w.starts_with(char::is_alphabetic) || !r.starts_with('[') { break }
        let open = t.len() - r.len();
        let end = closing(&t, open)?;
        if !t[end + 1..].trim_start().starts_with(',') { break }
        let k = end + 1 + t[end + 1..].find(',')?;
        // "x = [1, 2], y = [3, 4]" alone are data with names
        if !t[k + 1..].split(|c: char| !word(c)).any(|x| x == w) { if !t[k + 1..].contains("= [") && !t[k + 1..].contains("=[") { break } } else { n += 1 }
        t.replace_range(k..=k, ";");
        at = k + 1;
    }
    (n > 0).then_some(t)
}
/// `x_{1}` of Desmos is the letter x1. In a text with a backslash the braces are those of LaTeX.
fn indices(raw: &str) -> Option<String> {
    if raw.contains('\\') { return None }
    let mut t = raw.to_string();
    let mut from = 0;
    while let Some(k) = t[from..].find("_{").map(|k| k + from) {
        let end = t[k..].find('}')? + k;
        let (name, one) = (&t[k + 2..end], { let mut c = t[..k].chars().rev(); c.next().is_some_and(char::is_alphabetic) && !c.next().is_some_and(word) });
        if one && !name.is_empty() && name.chars().all(char::is_alphanumeric) { t = format!("{}{name}{}", &t[..k], &t[end + 1..]) } else { from = k + 2 }
    }
    (t != raw).then_some(t)
}
/// `[1...5]` and `[1, 3, ..., 11]` of Desmos
fn dots(raw: &str) -> Option<String> {
    let k = raw.find("...")?;
    let open = raw[..k].rfind('[')?;
    let end = closing(raw, open)?;
    let whole = |x: &str| x.trim().parse::<i64>().ok();
    let last = whole(&raw[k + 3..end].trim_start_matches([',', ' ']).to_string())?;
    let first: Vec<i64> = raw[open + 1..k].trim_end_matches([',', ' ']).split(',').map(whole).collect::<Option<_>>()?;
    let range = match &first[..] {
        [a] => format!("{a}:{last}"),
        [a, r @ ..] => { let d = r[0] - a; if d == 0 || !first.windows(2).all(|w| w[1] - w[0] == d) || (last - a) % d != 0 { return None } format!("{a}:{d}:{last}") }
        _ => return None,
    };
    // [n^2 for n = [1...5]]
    let mut head = raw[..open].to_string();
    if let Some((h, n)) = raw[..open].rsplit_once(" for ") { if let Some(n) = n.trim_end().strip_suffix('=').map(str::trim).filter(|n| n.chars().count() == 1) { head = format!("{h} for {n} in ") } }
    Some(format!("{head}[{range}]{}", &raw[end + 1..]))
}
/// `ROUND(3.14159;2)`: where the comma belongs to the number, a semicolon stands between the values.
fn semicolons(raw: &str) -> Option<String> {
    if !raw.contains(';') || raw.contains(['[', '{', '"', '\'']) { return None }
    let open = raw.find('(')?;
    let end = closing(raw, open)?;
    let inner = &raw[open + 1..end];
    if !inner.contains(';') || !raw[..open].ends_with(char::is_alphabetic) || raw.starts_with('=') || raw[..open].contains(['@', ';']) { return None }
    let b = inner.as_bytes();
    let digit = |k: Option<usize>| k.and_then(|k| b.get(k)).is_some_and(u8::is_ascii_digit);
    let mut out = String::new();
    for (k, c) in inner.char_indices() {
        match c { ';' => out.push_str(", "), ',' if digit(k.checked_sub(1)) && digit(Some(k + 1)) => out.push('.'), ',' => return None, c => out.push(c) }
    }
    Some(format!("{}{out}{}", &raw[..=open], &raw[end..]))
}
/// `y = x^2 + 1 for x > 0` and `(t, t^2) for 0 < t < 2`: what stands behind is the range, and not the condition of a claim.
fn domain(raw: &str) -> Option<String> {
    let (f, c) = raw.split_once(" for ")?;
    let (f, c) = (f.trim(), c.trim().trim_end_matches('.'));
    let formula = ["y =", "y=", "f(x) =", "f(x)=", "g(x) =", "g(x)="].iter().any(|h| f.strip_prefix(h).is_some_and(|r| !r.contains(['=', '<', '>', ',']))) || f.starts_with('(') && closing(f, 0) == Some(f.len() - 1) && f.contains(',') && !f.contains('=');
    let short = c.split(|c: char| !c.is_alphabetic()).all(|w| w.len() < 2 || w == "pi" || w == "theta");
    (formula && short && c.contains(['<', '>']) && !f.contains('{') && !c.contains(',')).then(|| format!("{f} {{{c}}}"))
}
/// `diff(sin(x), x$2)` of Maple
fn dollar(raw: &str) -> Option<String> {
    if !raw.contains("diff(") { return None }
    let k = raw.find('$')?;
    (raw[..k].ends_with(char::is_alphabetic) && raw[k + 1..].starts_with(|c: char| c.is_ascii_digit())).then(|| format!("{}, {}", &raw[..k], &raw[k + 1..]))
}
/// `dsolve(diff(y(x), x) = y(x), y(x))` of Maple: the equation with strokes.
fn ode(raw: &str) -> Option<String> {
    let t = raw.trim().trim_end_matches(';').strip_prefix("dsolve(")?.strip_suffix(')')?.replace(' ', "");
    // dsolve('D2y = -y', 'y(0) = 1') of MATLAB
    if t.starts_with('\'') {
        let t = t.trim_end_matches(",'x'").trim_matches('\'').replace("','", ", ").replace("D2y", "y''").replace("Dy", "y'").replace("==", "=").replace('=', " = ");
        return (t.contains("y'") && !t.contains('D')).then_some(t);
    }
    let t = t.strip_suffix(",y(x)").or_else(|| t.strip_suffix(",y(t)")).unwrap_or(&t);
    let t = t.strip_prefix('{').and_then(|t| t.strip_suffix('}')).unwrap_or(t);
    let v = if t.contains("y(t)") { "t" } else { "x" };
    let y = format!("y({v})");
    let t = t.replace(&format!("diff({y},{v},2)"), "y''").replace(&format!("diff({y},{v},{v})"), "y''").replace(&format!("diff({y},{v})"), "y'").replace(&y, "y").replace("==", "=");
    (t.contains("y'") && t.contains('=') && !t.contains("diff") && !t.contains("y(x") && !t.contains('{')).then(|| t.replace('=', " = ").replace(',', ", "))
}
/// `5 > 3 ? 1 : 0`
fn choice(raw: &str) -> Option<String> {
    let (c, r) = raw.split_once(" ? ")?;
    let (a, b) = r.split_once(" : ")?;
    let plain = |t: &str| !t.trim().is_empty() && !t.contains(['?', ':', ',']) && t.split(' ').all(|w| w.chars().filter(|c| c.is_alphabetic()).count() < 2);
    (plain(c) && plain(a) && plain(b)).then(|| format!("If[{}, {}, {}]", c.trim(), a.trim(), b.trim()))
}
/// `{x | x > 2}`: the numbers for which that holds.
fn builder(raw: &str) -> Option<String> {
    let t = raw.trim().strip_prefix('{')?.strip_suffix('}')?;
    let (x, c) = t.split_once(" | ").or_else(|| t.split_once(": "))?;
    let x = x.trim();
    (x.chars().count() == 1 && x.starts_with(char::is_alphabetic) && c.contains(['<', '>']) && !c.contains(['{', '|', ':', ',']) && c.split(|c: char| !word(c)).all(|w| w.len() < 2 || w.bytes().all(|b| b.is_ascii_digit())) && c.contains(x)).then(|| c.trim().to_string())
}
