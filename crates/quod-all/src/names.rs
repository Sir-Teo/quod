//! Small calculations over several lines: `rent = 900`, `food = 400`, `rent + food`. Every line but the last gives a name to a
//! number or a quantity, the last one uses the names, in a formula or in a question. Anything else is left to the reader of
//! working and of systems of equations, in which `x = 3` is a claim to be checked and no new name.
use quod_area::unit;
use quod_expr::Expr;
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
}
/// `f`, `sin` and `pi` have a meaning of their own.
fn is_name(t: &str) -> bool {
    let known = |n: &str| quod_expr::is_constant_sym(quod_expr::Sym::new(n)) || quod_engine::natural::formula(&format!("{n}(2)")).is_ok_and(|e| e.variables().is_empty());
    t.starts_with(char::is_alphabetic) && t.chars().count() <= 24 && t.chars().all(|c| c.is_alphanumeric() || c == '_') && !matches!(t, "e" | "i" | "pi" | "E" | "I") && (t.chars().count() == 1 || !known(t))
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
/// The formula with the values of its names in it, if it has at least one of them and nothing else that is unknown.
fn formula(t: &str, names: &[(String, Expr)]) -> Option<Expr> {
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
    let e = e.rebuild_with(&|t| t.as_sym().and_then(|s| letters.iter().position(|l| s.name().chars().eq([*l]))).map(|k| names[k].1.clone()), &mut |t| t);
    (e.variables().is_empty() && !e.any(&mut |t| t.is_list())).then_some(e)
}
/// How a value is typed again: `3 cm`, `900`.
pub fn typed(v: &Expr) -> String {
    match v.args_of("Quantity") {
        Some([n, u]) => format!("{n} {}", u.as_str().unwrap_or("")),
        _ => v.to_string(),
    }
}
/// A question in words with its names replaced. A letter alone is a name there only if it is no word, as `a` is. `None` if
/// the text would then say something else: `2 rent` is no 2 900, and the square of 5 cm is not 5 cm^2.
fn question(t: &str, names: &[(String, Expr)]) -> Option<String> {
    let (mut used, mut spoken) = (false, false);
    let mut out = String::new();
    let all = words(t);
    for (k, w) in all.iter().enumerate() {
        let Some(n) = names.iter().find(|n| n.0 == *w && !matches!(*w, "a" | "A")) else {
            spoken |= w.chars().filter(|c| c.is_alphabetic()).count() > 2;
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
/// `kernel` works out names that are made of earlier ones, without what its session has defined.
pub fn read(kernel: &Kernel, t: &str) -> Option<Small> {
    let parts = parts(t);
    if t.len() > 2000 || parts.len() > MOST + 1 || !t.contains('=') {
        return None;
    }
    let mut names: Vec<(String, Expr)> = vec![];
    let mut last = Last::Nothing;
    for (k, p) in parts.iter().enumerate() {
        let end = k + 1 == parts.len();
        let equation = end && k > 0 && p.to_lowercase().starts_with("solve ");
        let (name, value) = match p.split_once('=').filter(|_| !equation) {
            Some((n, v)) => (Some(n.trim()).filter(|n| is_name(n) && !names.iter().any(|(o, _)| o == n))?, v.trim()),
            None if end && k > 0 => {
                last = formula(p, &names).map(|e| Last::Formula(e, None)).or_else(|| question(p, &names).map(Last::Words))?;
                break;
            }
            None => return None,
        };
        let plain = unit::read(value).filter(unit::is).or_else(|| unit::typed(value).filter(Expr::is_number)).or_else(|| quod_ask::formula(value).filter(|e| e.variables().is_empty() && e.leaves() < 100 && !e.any(&mut |t| t.is_list() || matches!(t.head_name(), Some("Equal")))));
        match plain {
            Some(v) => names.push((name.into(), v)),
            None => {
                let e = formula(value, &names)?;
                if end {
                    last = Last::Formula(e, Some(name.into()));
                } else {
                    let r = kernel.fresh().answer(&e, quod_host::page::limits(10_000_000));
                    names.push((name.into(), r.value().ok()?.clone()));
                }
            }
        }
    }
    // Several letters with numbers and nothing to do are the solution of something, and a single letter with a number is one too
    if last == Last::Nothing && names.iter().any(|n| n.0.chars().count() < 2) {
        return None;
    }
    Some(Small { names, asked: parts.last()?.to_string(), last })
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
