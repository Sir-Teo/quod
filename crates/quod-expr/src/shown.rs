//! Text for a person, where `Display` writes what can be typed back in: without the quotes of texts and without the
//! functions that only say how something is to be written.
use crate::{sym, Expr, Node};

/// `head[args]` all the way down, as programs see it: `Plus[a, Times[2, b]]`.
pub fn full_form(e: &Expr) -> String {
    fn go(e: &Expr, o: &mut String) {
        let num = |e: &Expr| if let Node::Rat(r) = e.node() { format!("Rational[{}, {}]", r.num(), r.den()) } else { e.to_string() };
        // `2 + 3 I` is one number to a program.
        let imaginary = |e: &Expr| match (e.args_if(sym::TIMES), e.is(sym::I)) {
            (_, true) => Some("1".to_string()),
            (Some([k, i]), _) if k.is_number() && i.is(sym::I) => Some(num(k)),
            _ => None,
        };
        let complex = |e: &Expr| match e.args_if(sym::PLUS) {
            Some([a, b]) if a.is_number() => imaginary(b).map(|b| (num(a), b)),
            _ => imaginary(e).map(|b| ("0".into(), b)),
        };
        if o.len() > crate::LONGEST_TEXT {
            return;
        }
        if let Some((a, b)) = complex(e) {
            *o += &format!("Complex[{a}, {b}]");
            return;
        }
        if let Some(a) = e.as_assoc() {
            *o += "<|";
            for k in 0..a.len() {
                let (k0, v) = a.nth(k).unwrap();
                *o += if k > 0 { ", " } else { "" };
                go(k0, o);
                *o += " -> ";
                go(v, o);
            }
            *o += "|>";
            return;
        }
        if e.is_list() {
            *o += "List[";
            for k in 0..e.len() {
                *o += if k > 0 { ", " } else { "" };
                go(&e.at(k).unwrap(), o);
            }
            *o += "]";
            return;
        }
        match e.node() {
            Node::Fn(h, a) => {
                go(h, o);
                *o += "[";
                for (k, x) in a.iter().enumerate() {
                    *o += if k > 0 { ", " } else { "" };
                    go(x, o);
                }
                *o += "]";
            }
            _ => *o += &num(e),
        }
    }
    if e.depth() > 1500 {
        return e.to_string();
    }
    let mut o = String::new();
    go(e, &mut o);
    o
}
/// The text of a value that says how it is to be written, such as `FullForm[a + b]`, or else `None`.
pub fn dressed(e: &Expr) -> Option<String> {
    let a = e.args();
    let all = |x: &Expr, between: &str| if x.is_list() { (0..x.len()).map(|k| plain(&x.at(k).unwrap())).collect::<Vec<_>>().join(between) } else { plain(x) };
    Some(match (e.head_name()?, a) {
        ("FullForm", [x]) => full_form(x),
        ("InputForm", [x]) => x.to_string(),
        ("BaseForm", [x, b]) => in_base(x, u32::try_from(b.as_i64()?).ok().filter(|b| (2..=36).contains(b))?)?,
        ("OutputForm" | "StandardForm" | "TraditionalForm" | "HoldForm" | "Defer", [x]) | ("Style", [x, ..]) => plain(x),
        ("TeXForm", [x]) => crate::to_tex(x),
        ("Short", [x]) => plain_to(x, 78),
        ("Short", [x, n]) => plain_to(x, 78 * usize::try_from(n.as_i64()?).ok()?.clamp(1, 10_000)),
        ("Row", [x]) => all(x, ""),
        ("Row", [x, between]) => all(x, &plain(between)),
        ("Column", [x, ..]) => all(x, "\n"),
        _ => return None,
    })
}
/// 255 in base 16 as `ff₁₆`, also in lists. Only whole numbers.
fn in_base(e: &Expr, b: u32) -> Option<String> {
    if e.is_list() {
        return (e.len() < 10_000).then(|| (0..e.len()).map(|k| in_base(&e.at(k).unwrap(), b)).collect::<Option<Vec<_>>>())?.map(|v| format!("{{{}}}", v.join(", ")));
    }
    let low: String = b.to_string().chars().filter_map(|c| char::from_u32('₀' as u32 + c.to_digit(10)?)).collect();
    let n = e.as_int().filter(|n| n.bits() < 20_000)?;
    let (mut rest, mut d) = (n.abs(), vec![]);
    while !rest.is_zero() || d.is_empty() {
        let (q, r) = rest.divrem(&b.into());
        d.push(char::from_digit(r.to_i64()? as u32, b)?);
        rest = q;
    }
    Some(format!("{}{}{low}", if n.is_neg() { "-" } else { "" }, d.iter().rev().collect::<String>()))
}
/// `1.5*^-6` is what can be typed. People write 1.5 × 10^-6.
pub fn powers(t: &str) -> String {
    t.replace("*^", " × 10^")
}
/// `e` for a person.
pub fn plain(e: &Expr) -> String {
    plain_to(e, crate::LONGEST_TEXT)
}
fn plain_to(e: &Expr, most: usize) -> String {
    if let Some(t) = e.as_str() {
        return t.to_string();
    }
    if let Some(t) = dressed(e) {
        return t;
    }
    if e.depth() > 1500 {
        return e.text(most).0;
    }
    // What is dressed further inside becomes a text, except that a formula stays one.
    let is = |t: &Expr| !t.is_atom() && matches!(t.head_name(), Some("HoldForm" | "Defer" | "FullForm" | "InputForm" | "OutputForm" | "StandardForm" | "TraditionalForm" | "Style" | "TeXForm" | "Short" | "Row" | "Column" | "BaseForm"));
    let e = if e.any(&mut |t| is(t)) {
        e.rebuild_with(&|t| match (t.head_name(), t.args()) {
            (Some("HoldForm" | "Defer" | "OutputForm" | "StandardForm" | "TraditionalForm"), [x]) if !x.any(&mut |t| is(t)) => Some(x.clone()),
            _ if is(t) => dressed(t).map(Expr::str),
            _ => None,
        }, &mut |t| t)
    } else {
        e.clone()
    };
    let s = e.text(most).0;
    if !s.contains('"') {
        return s;
    }
    // Between quotes the text stands as it would be typed.
    let (mut out, mut c, mut inside) = (String::with_capacity(s.len()), s.chars(), false);
    while let Some(x) = c.next() {
        match x {
            '"' => inside = !inside,
            '\\' if inside => match c.next() {
                Some('n') => out.push('\n'),
                Some('t') => out.push('\t'),
                Some('r') => out.push('\r'),
                Some(x) => out.push(x),
                None => {}
            },
            x => out.push(x),
        }
    }
    out
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn for_a_person() {
        let p = |s: &str| plain(&crate::parse(s).unwrap());
        for (s, t) in [("{\"a\", 1}", "{a, 1}"), ("FullForm[a + 2 b]", "Plus[a, Times[2, b]]"), ("FullForm[1/2 + x]", "Plus[Times[1, Power[2, -1]], x]"), ("HoldForm[1 + 1]", "1 + 1"), ("{HoldForm[1 + 1], 3}", "{1 + 1, 3}"), ("Row[{\"a\", x, 2}, \"-\"]", "a-x-2"), ("{Row[{1, 2}], \"q\\\"r\"}", "{12, q\"r}"), ("Short[f[x]]", "f[x]"), ("BaseForm[255, 16]", "ff₁₆"), ("BaseForm[{-5, 2}, 2]", "{-101₂, 10₂}")] {
            assert_eq!(p(s), t, "{s}");
        }
        assert_eq!(full_form(&Expr::frac(-3, 4)), "Rational[-3, 4]");
        assert_eq!(full_form(&Expr::ints(vec![1, 2])), "List[1, 2]");
    }
}
