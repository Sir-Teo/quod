//! Sums and products of measurements, as people type them: `2.30 ± 0.05 times 4.1 ± 0.1`, `(3.2 ± 0.1 m)/(1.5 +- 0.1 s)`.
use super::{is_around, quantity, typed, unit};
use quod_expr::Expr;

const DEEPEST: usize = 24;
/// The words for the signs, and `+-` with a space after it: `5 +-3` is 2.
fn plain(t: &str) -> String {
    let mut t = format!(" {} ", t.trim());
    for (w, s) in [("+/-", "±"), (" +- ", " ± "), (" plus or minus ", " ± "), (" times ", " * "), (" multiplied by ", " * "), (" divided by ", " / "), (" plus ", " + "), (" minus ", " - "), ("×", "*"), ("·", "*"), ("−", "-"), ("÷", "/")] {
        t = t.replace(w, s);
    }
    t.trim().to_string()
}
/// `None` if there is no `±` in it, or anything that is not a number, a unit, a sign or a bracket.
pub fn read(t: &str) -> Option<Expr> {
    let t = plain(t);
    if !t.contains('±') || t.len() > 400 {
        return None;
    }
    let mut p = At { t: &t, deep: 0 };
    let e = p.sum()?;
    p.t.trim().is_empty().then_some(e)
}
struct At<'a> {
    t: &'a str,
    deep: usize,
}
impl At<'_> {
    fn sign(&mut self, of: &[char]) -> Option<char> {
        self.t = self.t.trim_start();
        let c = self.t.chars().next().filter(|c| of.contains(c))?;
        self.t = &self.t[c.len_utf8()..];
        Some(c)
    }
    fn sum(&mut self) -> Option<Expr> {
        let mut v = vec![self.product()?];
        while let Some(c) = self.sign(&['+', '-']) {
            let e = self.product()?;
            v.push(if c == '-' { Expr::call("Times", vec![Expr::from(-1), e]) } else { e });
        }
        Some(if v.len() == 1 { v.remove(0) } else { Expr::call("Plus", v) })
    }
    fn product(&mut self) -> Option<Expr> {
        let mut v = vec![self.power()?];
        while let Some(c) = self.sign(&['*', '/']) {
            let e = self.power()?;
            v.push(if c == '/' { Expr::call("Power", vec![e, Expr::from(-1)]) } else { e });
        }
        Some(if v.len() == 1 { v.remove(0) } else { Expr::call("Times", v) })
    }
    fn power(&mut self) -> Option<Expr> {
        let e = self.atom()?;
        if self.sign(&['^']).is_none() {
            return Some(e);
        }
        Some(Expr::call("Power", vec![e, self.number()?]))
    }
    fn number(&mut self) -> Option<Expr> {
        self.t = self.t.trim_start();
        let minus = self.t.starts_with('-') as usize;
        let k = minus + self.t[minus..].find(|c: char| !(c.is_ascii_digit() || matches!(c, '.' | ','))).unwrap_or(self.t.len() - minus);
        let e = typed(&self.t[..k])?;
        self.t = &self.t[k..];
        Some(e)
    }
    fn atom(&mut self) -> Option<Expr> {
        let e = if self.sign(&['(']).is_some() {
            self.deep += 1;
            let e = if self.deep > DEEPEST { None } else { self.sum() }?;
            self.deep -= 1;
            self.sign(&[')'])?;
            e
        } else {
            let v = self.number()?;
            match self.sign(&['±']) {
                Some(_) => Expr::call("Around", vec![v, self.number()?]),
                None => v,
            }
        };
        // The unit goes on to a sign that stands apart, or to the end of a bracket
        let u = self.t.trim_start();
        let ends = |k: usize, c: char| matches!(c, ')' | '(' | '+' | '±') || matches!(c, '*' | '/' | '-') && u[..k].ends_with(' ');
        let name = u[..u.char_indices().find(|(k, c)| ends(*k, *c)).map_or(u.len(), |x| x.0)].trim_end();
        if !name.starts_with(|c: char| c.is_alphabetic() || matches!(c, '°' | '%' | 'µ')) {
            return Some(e);
        }
        unit(name)?;
        let plain = e.is_number() || is_around(&e);
        self.t = &u[name.len()..];
        plain.then(|| quantity(e, name))
    }
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn signs_and_units() {
        for (t, want) in [
            ("2.30 +- 0.05 times 4.1 +- 0.1", "Around[23/10, 1/20]*Around[41/10, 1/10]"),
            ("3.2 ± 0.1 m * 2 m", "Quantity[Around[16/5, 1/10], \"m\"]*Quantity[2, \"m\"]"),
            ("(5 ± 1 m/s)^2 / 3", "Quantity[Around[5, 1], \"m/s\"]^2/3"),
            ("-1 +/- 0.5 + 4", "Around[-1, 1/2] + 4"),
            ("5 ± 1 - 3 ± 2 kg", "Around[5, 1] - Quantity[Around[3, 2], \"kg\"]"),
        ] {
            assert_eq!(read(t).map(|e| e.to_string()), Some(quod_expr::parse(want).unwrap().to_string()), "{t}");
        }
        for t in ["5 +-3", "x ± 2", "3 ± 1 apples", "(3 ± 1", "3 ± -1 +", "3 m + 2 m"] {
            assert_eq!(read(t), None, "{t}");
        }
        assert_eq!(read(&("(".repeat(300) + "1 ± 1")), None);
    }
}
