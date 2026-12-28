//! Small calculations over several lines: `rent = 900`, `food = 400`, `rent + food`. Every line but the last gives a name to a
//! number or a quantity, the last one uses the names, in a formula or in a question. Anything else is left to the reader of
//! working and of systems of equations, in which `x = 3` is a claim to be checked and no new name.
use quod_area::unit;
use quod_expr::{Expr, Sym};
use quod_kernel::Kernel;

/// More names than this are a table and no small calculation.
const MOST: usize = 12;
#[derive(Clone, Debug, PartialEq)]
pub enum Last {
    /// A formula with the values in it, and the name it gives to its value.
    Formula(Expr, Option<String>),
    /// A question in words with the values in it.
    Words(String),
    /// Nothing is asked yet.
    Nothing,
}
#[derive(Clone, Debug, PartialEq)]
pub struct Small {
    /// The names in their order, as they were typed and what they stand for.
    pub names: Vec<(String, Expr)>,
    /// The last line as it was typed.
    pub asked: String,
    pub last: Last,
    /// Was a decimal typed? Then 17.5 is shown as that, and otherwise 35/2 stays a fraction.
    pub points: bool,
}
/// `f`, `sin` and `pi` have a meaning of their own.
fn is_name(t: &str) -> bool {
    let known = |n: &str| quod_expr::is_constant_sym(Sym::new(n)) || quod_engine::natural::formula(&format!("{n}(2)")).is_ok_and(|e| e.variables().is_empty());
    t.starts_with(char::is_alphabetic) && t.chars().count() <= 24 && t.chars().all(|c| c.is_alphanumeric() || c == '_') && !matches!(t, "e" | "i" | "pi" | "E" | "I") && (t.chars().count() == 1 || !known(t))
}
/// `++x` and `ValueQ[x]` are about the name and not about its value.
fn asks_for_name(kernel: &Kernel, t: &str) -> bool {
    let holds = |s: Sym| kernel.fork().answer(&Expr::call("Attributes", vec![Expr::symbol(s)]), quod_host::page::limits(1_000_000)).value().is_ok_and(|v| v.args().iter().any(|a| a.as_sym().is_some_and(|a| a.name().starts_with("Hold"))));
    let own = |t: &Expr| t.args().iter().any(|a| a.as_sym().is_some_and(|s| !quod_expr::is_constant_sym(s)));
    (t.contains('[') || t.contains("++") || t.contains("--")) && quod_expr::parse(t).is_ok_and(|e| e.any(&mut |t| own(t) && t.head_sym().is_some_and(holds)))
}
/// Lines, or parts between semicolons and commas. The comma of 1,200 stands between digits.
fn parts(t: &str) -> Vec<&str> {
    let mut v = vec![];
    let mut from = 0;
    let mut deep = 0;
    for (k, c) in t.char_indices() {
        match c {
            '(' | '[' | '{' => deep += 1,
            ')' | ']' | '}' => deep -= 1,
            _ => {}
        }
        let digit = |c: Option<char>| c.is_some_and(|c| c.is_ascii_digit());
        if matches!(c, '\n' | ';') || c == ',' && deep == 0 && !(digit(t[..k].chars().next_back()) && digit(t[k + 1..].chars().next())) {
            v.push(&t[from..k]);
            from = k + 1;
        }
    }
    v.push(&t[from..]);
    v.into_iter().map(str::trim).filter(|p| !p.is_empty()).collect()
}
/// The words of a text and what is between them.
fn words(t: &str) -> Vec<&str> {
    let mut v = vec![];
    let mut from = 0;
    let word = |c: char| c.is_alphanumeric() || c == '_';
    for (k, c) in t.char_indices().skip(1) {
        let before = t[..k].chars().next_back().unwrap_or(' ');
        // 2x is a number and a letter
        if word(c) != word(before) || word(c) && before.is_ascii_digit() && !c.is_ascii_digit() && t[from..k].chars().all(|c| c.is_ascii_digit()) || !word(c) {
            v.push(&t[from..k]);
            from = k;
        }
    }
    v.push(&t[from..]);
    v
}
/// `mass * 9.81 m/s^2` with a name for each number with a unit, longest first: `9.81 m/s^2` and not `9.81 m`.
fn measures(t: &str, names: &[(String, Expr)]) -> Option<(String, Vec<(String, Expr)>)> {
    let (mut out, mut all, mut from, mut found) = (String::new(), names.to_vec(), 0, 0);
    let ends: Vec<usize> = t.char_indices().map(|c| c.0).chain([t.len()]).collect();
    let starts = |k: usize| t[k..].starts_with(|c: char| c.is_ascii_digit()) && !t[..k].ends_with(|c: char| c.is_alphanumeric() || matches!(c, '.' | '^' | '_'));
    for k in ends.iter().copied().filter(|k| *k < t.len()).collect::<Vec<_>>() {
        if k < from || !starts(k) {
            continue;
        }
        let whole = |j: &usize| *j > k && *j <= k + 40 && t[k..*j].contains(char::is_alphabetic) && !t[*j..].starts_with(char::is_alphanumeric) && !t[k..*j].ends_with(' ');
        let read = |j: &usize| unit::read(&t[k..*j]).filter(unit::is).map(|q| (*j, q));
        if let Some((j, q)) = ends.iter().rev().filter(|j| whole(j)).find_map(read) {
            found += 1;
            let n = format!("measure{}", ["", "a", "b", "c", "d"].get(found - 1)?);
            out += &format!("{}{n}", &t[from..k]);
            all.push((n, q));
            from = j;
        }
    }
    (found > 0).then(|| (out + &t[from..], all))
}
/// The formula with the values of its names in it, if it has at least one of them and nothing else that is unknown.
pub fn formula(t: &str, names: &[(String, Expr)]) -> Option<Expr> {
    plain_formula(t, names).or_else(|| measures(t, names).and_then(|(t, all)| plain_formula(&t, &all)))
}
/// A percentage is a number where it is multiplied, and beside 1: `price (1 + tax)`. In `price - discount` it is a share of
/// something that nobody has named, so that stays open.
fn shares(e: &Expr) -> Option<Expr> {
    let share = |t: &Expr| t.args_of("Quantity").filter(|q| q[1].as_str() == Some("%")).map(|q| q[0].clone());
    let bare = |t: &Expr| share(t).is_some() || t.args_of("Times").is_some_and(|v| v.iter().any(|x| share(x).is_some()) && v.iter().all(|x| share(x).is_some() || x.is_number()));
    let open = |t: &Expr| t.args_of("Plus").is_some_and(|v| v.iter().any(bare) && v.iter().any(|x| !bare(x) && !x.is_int(1)));
    if e.any(&mut |t| open(t)) {
        return None;
    }
    Some(e.rebuild_with(&|t| share(t).map(|n| Expr::call("Times", vec![n, Expr::frac(1, 100)])), &mut |t| t))
}
fn plain_formula(t: &str, names: &[(String, Expr)]) -> Option<Expr> {
    if t.contains(['=', '<', '>', '[', '?']) {
        return None;
    }
    // School notation knows letters and no words, so each name becomes a letter that is not in the text
    let own = |w: &str| names.iter().position(|n| n.0 == w);
    let mut free = ('a'..='z').chain('A'..='Z').filter(|c| !matches!(c, 'e' | 'i' | 'd' | 'f' | 'g' | 'E' | 'I' | 'C' | 'D' | 'N' | 'O') && !t.contains(*c) && !names.iter().any(|n| n.0.len() == 1 && n.0.starts_with(*c)));
    let letters: Vec<char> = names.iter().map(|_| free.next()).collect::<Option<_>>()?;
    let mut used = false;
    let mut out = String::new();
    for w in words(t) {
        // m v^2 may be typed as mv^2
        let glued = || w.chars().map(|c| own(c.encode_utf8(&mut [0; 4]))).collect::<Option<Vec<usize>>>().filter(|v| v.len() > 1);
        match own(w).map(|k| vec![k]).or_else(glued) {
            Some(v) => {
                used = true;
                if out.ends_with(|c: char| c.is_ascii_digit() || c == ')') {
                    out.push('*');
                }
                out += &v.iter().map(|k| letters[*k].to_string()).collect::<Vec<_>>().join("*");
                out.push(' ');
            }
            // rent (1 + x) is a product
            None if w == "(" && used && out.trim_end().ends_with(|c: char| letters.contains(&c)) => out += "*(",
            None => out += w,
        }
    }
    let e = used.then(|| quod_ask::formula(&out))??;
    if e.any(&mut |t| t.is_list()) { return None }
    let e = e.rebuild_with(&|t| t.as_sym().and_then(|s| letters.iter().position(|l| s.name().chars().eq([*l]))).map(|k| names[k].1.clone()), &mut |t| t);
    if e.variables().is_empty() { shares(&e) } else { None }
}
/// `Pi*Quantity[4, "cm^2"]` as one quantity.
pub fn gathered(v: &Expr) -> Expr {
    let Some((mut q, mut n)) = v.args_of("Times").map(|f| f.iter().cloned().partition::<Vec<Expr>, _>(|x| x.args_of("Quantity").is_some())) else { return v.clone() };
    let Some([m, u]) = q.pop().filter(|_| q.is_empty()).as_ref().and_then(|q| q.args_of("Quantity")).map(|q| [q[0].clone(), q[1].clone()]) else { return v.clone() };
    n.push(m);
    Expr::call("Quantity", vec![quod_engine::arith::canon(&Expr::call("Times", n)), u])
}
/// How a value is typed again: `3 cm`, `900`.
pub fn typed(v: &Expr) -> String {
    match gathered(v).args_of("Quantity") {
        Some([n, u]) => format!("{n} {}", u.as_str().unwrap_or("")),
        _ => v.to_string(),
    }
}
/// A question in words with its names replaced. A letter alone is a name there only if it is no word, as `a` is. `None` if
/// the text would then say something else: `2 rent` is no 2 900, and the square of 5 cm is not 5 cm^2.
fn question(t: &str, names: &[(String, Expr)], from: usize) -> Option<String> {
    let (mut used, mut spoken) = (false, false);
    let mut out = String::new();
    let all = words(t);
    for (k, w) in all.iter().enumerate() {
        let Some(n) = names.iter().find(|n| n.0 == *w && k >= from && !matches!(*w, "a" | "A")) else {
            spoken |= *w == "of" || w.chars().filter(|c| c.is_alphabetic()).count() > 2;
            out += w;
            continue;
        };
        used = true;
        let next = all[k + 1..].iter().find(|w| !w.trim().is_empty()).and_then(|w| w.chars().next()).unwrap_or(' ');
        if next.is_ascii_digit() || next == '(' {
            return None;
        }
        let times = out.trim_end().ends_with(|c: char| c.is_ascii_digit() || c == ')');
        if n.1.args_of("Quantity").is_some() {
            if times || next == '^' {
                return None;
            }
            out += &typed(&n.1);
        } else {
            let plain = typed(&n.1);
            let plain = if plain.bytes().all(|c| c.is_ascii_digit() || c == b'.') { plain } else { format!("({plain})") };
            out += &format!("{}{plain}", if times { "* " } else { "" });
        }
    }
    (used && spoken).then_some(out)
}
/// A line of a session in which words stand for quantities, `force = mass * 9.81 m/s^2`: the name it gives, and the formula
/// with the values in it. Without quantities the language says the same, and shows the names.
pub fn line(k: &Kernel, t: &str) -> Option<(Option<String>, Expr)> {
    if t.len() > 2000 || t.contains(['[', '{', ';', '"', ':', '%', '\n']) {
        return None;
    }
    let (name, f) = match t.split_once('=') {
        Some((n, v)) => (Some(Some(n.trim()).filter(|n| n.chars().count() > 1 && is_name(n))?), v),
        None => (None, t),
    };
    let mut names: Vec<(String, Expr)> = vec![];
    for w in words(f).into_iter().filter(|w| w.starts_with(char::is_alphabetic) && k.valued(Sym::new(w))) {
        if !names.iter().any(|n| n.0 == w) {
            let v = k.fork().answer(&Expr::sym(w), quod_host::page::limits(10_000_000)).value().ok()?.clone();
            names.push((w.into(), Some(v).filter(|v| v.is_number() || unit::is(v))?));
        }
    }
    let e = formula(f, &names).filter(|_| !names.is_empty())?;
    if !e.any(&mut |t| t.head_name() == Some("Quantity")) {
        return None;
    }
    // 10 kg times 9.81 m/s^2 are newtons to everybody
    let v = k.fork().answer(&e, quod_host::page::limits(10_000_000)).value().ok().cloned();
    let unit = v.and_then(|v| unit::named(v.args_of("Quantity")?.get(1)?.as_str()?));
    Some((name.map(String::from), unit.map_or(e.clone(), |u| Expr::call("ConvertTo", vec![e.clone(), Expr::str(u)]))))
}
/// A sentence of a session with the values of its names in it, for `side = 4` and then "area of a square with side side". A word
/// that is also the name of what is asked, as `side` is there, stands for its value only at the end.
pub fn sentences(k: &Kernel, t: &str) -> Vec<String> {
    if t.len() > 2000 || t.contains(['[', '{', '"', '\n']) {
        return vec![];
    }
    let all = words(t);
    let mut names: Vec<(String, Expr)> = vec![];
    for w in all.iter().filter(|w| w.chars().count() > 1 && w.starts_with(char::is_alphabetic) && k.valued(Sym::new(w))) {
        let v = k.fork().answer(&Expr::sym(w), quod_host::page::limits(10_000_000)).value().ok().cloned();
        names.extend(v.filter(|v| v.is_number() || unit::is(v)).map(|v| (w.to_string(), v)));
    }
    let Some(last) = all.iter().rposition(|w| names.iter().any(|n| n.0 == *w)) else { return vec![] };
    let mut v: Vec<String> = [last, 0].iter().filter_map(|from| question(t, &names, *from)).collect();
    v.dedup();
    v
}
/// A measurement keeps the name it was given: `a - a` is nothing, and no difference of two measurements.
fn measured(v: &Expr, name: &str) -> Expr {
    v.rebuild_with(&|t| match t.args_of("Around")? {
        [v, e] => Some(Expr::call("Around", vec![v.clone(), e.clone(), Expr::list(vec![Expr::list(vec![Expr::str(name), e.clone()])])])),
        _ => None,
    }, &mut |t| t)
}
/// `kernel` works out names that are made of earlier ones, without what its session has defined.
pub fn read(kernel: &Kernel, t: &str) -> Option<Small> {
    let parts = parts(t);
    if t.len() > 2000 || parts.len() > MOST + 1 || !t.contains('=') || parts.last().is_some_and(|p| asks_for_name(kernel, p)) {
        return None;
    }
    let (mut names, mut made): (Vec<(String, Expr)>, Vec<(&str, Expr)>) = (vec![], vec![]);
    let mut last = Last::Nothing;
    for (k, p) in parts.iter().enumerate() {
        let end = k + 1 == parts.len();
        let equation = end && k > 0 && p.to_lowercase().starts_with("solve ");
        let (name, value) = match p.split_once('=').filter(|_| !equation) {
            Some((n, v)) => (Some(n.trim()).filter(|n| is_name(n) && !names.iter().any(|(o, _)| o == n))?, v.trim()),
            None if end && k > 0 => {
                // A name alone asks for the formula that made its value, which also says how sure that is
                let own = made.iter().find(|m| m.0 == *p).map(|m| m.1.clone());
                last = own.or_else(|| formula(p, &names)).map(|e| Last::Formula(e, None)).or_else(|| question(p, &names, 0).map(Last::Words))?;
                break;
            }
            None => return None,
        };
        let plain = unit::read(value).filter(unit::is).or_else(|| unit::typed(value).filter(Expr::is_number)).or_else(|| quod_ask::formula(value).filter(|e| e.variables().is_empty() && e.leaves() < 100 && !e.any(&mut |t| t.is_list() || matches!(t.head_name(), Some("Equal")))));
        match plain {
            Some(v) => names.push((name.into(), measured(&v, name))),
            None => {
                let e = formula(value, &names)?;
                if end {
                    last = Last::Formula(e, Some(name.into()));
                } else {
                    let r = kernel.fresh().answer(&e, quod_host::page::limits(10_000_000));
                    names.push((name.into(), r.value().ok()?.clone()));
                    made.push((name, e));
                }
            }
        }
    }
    // Several letters with numbers and nothing to do are the solution of something, and a single letter with a number is one too
    if last == Last::Nothing && names.iter().any(|n| n.0.chars().count() < 2) {
        return None;
    }
    Some(Small { names, asked: parts.last()?.to_string(), last, points: t.as_bytes().windows(3).any(|w| w[0].is_ascii_digit() && w[1] == b'.' && w[2].is_ascii_digit()) })
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn lines_with_names() {
        let s = crate::shared();
        let value = |t: &str| match read(&s.kernel(), t).map(|s| s.last) {
            Some(Last::Formula(e, _)) => crate::shared().kernel().answer(&e, quod_host::page::limits(10_000_000)).value().map_or_else(|e| format!("! {}", e.text), |v| s.reader.table.say(v)),
            Some(Last::Words(t)) => t,
            Some(Last::Nothing) => "named".into(),
            None => "-".into(),
        };
        for (t, want) in [
            ("rent = 900, food = 400, rent + food", "1300"),
            ("rent = 1,200\nfood = 400\n\nrent + food", "1600"),
            ("a = 3; b = 4; sqrt(a^2 + b^2)", "5"),
            ("a = 3, b = 4, c = sqrt(a^2 + b^2)", "5"),
            ("price = 80, tax = price * 0.2, price + tax", "96"),
            ("mass = 2 kg\nspeed = 3 m/s\n1/2 mass speed^2", "9 kg*m^2/s^2"),
            ("m = 2 kg, v = 3 m/s, 1/2mv^2", "9 kg*m^2/s^2"),
            ("rent = 900\nrent (1 + 1/2)", "1350"),
            ("rent = 900\n2rent", "1800"),
            ("r = 5 cm\narea of a circle with radius r", "area of a circle with radius 5 cm"),
            ("rent = 900\nsolve x + rent = 1000", "solve x + 900 = 1000"),
            ("rent = 900\n20% of rent", "180"),
            ("price = 80, tax = 19%, price*(1+tax)", "95.2"),
            ("price = 80, off = 25%, price*off", "20"),
            // One measurement, however often its name stands there, and two of them
            ("a = Around[5.0, 0.3]; a - a", "0 ± 0"),
            ("a = Around[5.0, 0.3]; b = Around[5.0, 0.4]; a - b", "0.0 ± 0.5"),
            // 25% of what? Of the price, says everybody, but the line does not
            ("price = 80, off = 25%, price - off", "-"),
            ("mass = 10 kg, force = mass * 9.81 m/s^2, force", "98.1 m*kg/s^2"),
            ("w = 5 m, w * 3 m", "15 m^2"),
            ("rent = 900", "named"),
            ("speed = 3 m/s", "named"),
            // Working, systems and equations are none of this
            ("x = 3", "-"),
            ("x = 3\ny = 4", "-"),
            ("2x + 3 = 7\n2x = 4\nx = 2", "-"),
            ("x + y = 5, x - y = 1", "-"),
            ("y = 2x, x = 3", "-"),
            ("a = 3\na = 4\na + 1", "-"),
            ("x = 3\nx^2 = 9", "-"),
            ("rent = 900\nis 2 rent - 1 prime", "is 2 * 900 - 1 prime"),
            ("rent = 1/2\nis rent^2 a square", "is (1/2)^2 a square"),
            ("side = 5 cm\nwhat is side^2", "-"),
            // The page then names the word that has no value
            ("rent = 900, food = 400, rent + fuel", "900 + fuel"),
            ("sin = 3, sin + 1", "-"),
            ("f(x) = 3, x + 1", "-"),
        ] {
            assert_eq!(value(t), want, "{t}");
        }
        assert!(value("m = 2 kg, v = 3 m/s, m + v").starts_with("! "), "{}", value("m = 2 kg, v = 3 m/s, m + v"));
    }
}
