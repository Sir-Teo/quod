//! Sentences for people. An area never glues one together: it gives a pattern and what goes into its gaps. The host puts
//! the values in as it shows them everywhere, and a translation needs one line for each pattern.
use quod_expr::Expr;
use std::borrow::Cow;

/// `say!("The side {a} is longer than {b}", a, b = &x[1])`
#[derive(Clone, Debug, PartialEq)]
pub struct Say {
    pub pattern: Cow<'static, str>,
    pub with: Vec<(Cow<'static, str>, Expr)>,
}
impl Say {
    #[doc(hidden)]
    pub fn new(pattern: &'static str, with: Vec<(&'static str, Expr)>) -> Say {
        Say { pattern: pattern.into(), with: with.into_iter().map(|w| (w.0.into(), w.1)).collect() }
    }
    /// For hosts: a finished sentence, such as one of the kernel.
    #[doc(hidden)]
    pub fn raw(text: String) -> Say {
        Say { pattern: text.into(), with: vec![] }
    }
    /// As part of a value, such as a picture: the text, or `Say["{n} points", {"n" -> 3}]`.
    pub fn expr(&self) -> Expr {
        let gaps = self.with.iter().map(|w| Expr::call("Rule", vec![Expr::str(&*w.0), w.1.clone()])).collect();
        let text = Expr::str(&*self.pattern);
        if self.with.is_empty() { text } else { Expr::call("Say", vec![text, Expr::list(gaps)]) }
    }
    pub fn of(e: &Expr) -> Option<Say> {
        if let Some(t) = e.as_str() {
            return Some(Say::raw(t.into()));
        }
        let [t, gaps] = e.args_of("Say")? else { return None };
        let gap = |r: &Expr| r.args_of("Rule").and_then(|r| Some((r[0].as_str()?.to_string().into(), r[1].clone())));
        Some(Say { pattern: t.as_str()?.to_string().into(), with: gaps.args().iter().map(gap).collect::<Option<_>>()? })
    }
    /// The sentence in the language of `pattern`, which is that of this one or its translation.
    pub fn put(&self, pattern: &str, show: &dyn Fn(&Expr) -> String) -> String {
        let (mut out, mut rest) = (String::new(), pattern);
        while let Some(k) = rest.find('{').filter(|_| !self.with.is_empty()) {
            let end = rest[k..].find('}').map_or(rest.len(), |e| k + e);
            out.push_str(&rest[..k]);
            match self.with.iter().find(|w| w.0 == &rest[k + 1..end]) {
                Some((_, e)) => out.push_str(&e.as_str().map_or_else(|| show(e), String::from)),
                None => out.push_str(rest.get(k..=end).unwrap_or("")),
            }
            rest = rest.get(end + 1..).unwrap_or("");
        }
        out + rest
    }
    pub fn text(&self, show: &dyn Fn(&Expr) -> String) -> String {
        self.put(&self.pattern, show)
    }
}
/// There is no such conversion for a `String`, so that no finished sentence comes in.
impl From<&'static str> for Say {
    fn from(t: &'static str) -> Say {
        Say::new(t, vec![])
    }
}
/// What can stand in a gap.
pub trait Fill {
    fn fill(&self) -> Expr;
}
impl Fill for Expr {
    fn fill(&self) -> Expr {
        self.clone()
    }
}
impl Fill for str {
    fn fill(&self) -> Expr {
        Expr::str(self)
    }
}
impl Fill for String {
    fn fill(&self) -> Expr {
        Expr::str(self.as_str())
    }
}
impl Fill for i64 {
    fn fill(&self) -> Expr {
        Expr::from(*self)
    }
}
impl Fill for usize {
    fn fill(&self) -> Expr {
        Expr::from(*self as i64)
    }
}
impl Fill for f64 {
    fn fill(&self) -> Expr {
        Expr::real(*self)
    }
}
impl<T: Fill + ?Sized> Fill for &T {
    fn fill(&self) -> Expr {
        (**self).fill()
    }
}
#[macro_export]
macro_rules! say {
    ($p:literal $(, $n:ident $(= $v:expr)?)* $(,)?) => { $crate::Say::new($p, vec![$((stringify!($n), $crate::say!(@ $n $(, $v)?))),*]) };
    (@ $n:ident) => { $crate::Fill::fill(&$n) };
    (@ $n:ident, $v:expr) => { $crate::Fill::fill(&$v) };
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn gaps_are_filled_in_any_order() {
        let (a, n) = (Expr::sym("x"), 3usize);
        let s = say!("{a} is more than {b}, {n} times", a, n, b = "{a}");
        let show = |e: &Expr| e.to_string();
        assert_eq!(s.text(&show), "x is more than {a}, 3 times");
        assert_eq!(s.put("{n} Mal ist {a} mehr als {b}", &show), "3 Mal ist x mehr als {a}");
        assert_eq!(Say::of(&s.expr()).unwrap().text(&show), s.text(&show));
        assert_eq!(Say::from("a {b} c").text(&show), "a {b} c");
    }
}
