//! Sums as they are read aloud: "twice the sum of 3 and 4" is 2*(3 + 4). A sum, a difference, a product and a quotient that are
//! named hold together, whatever stands before or behind them. Where the words behind may belong to the last number alone, as in
//! "the sum of 3 and 4 times 2", the page says how the other reading is written.
use crate::teller::Said;

/// What was read: the text, its value, and how tightly it holds together: 1 a sum, 2 a product, 3 a number or a bracket
type Part = (String, f64, u8);
struct Reader<'a> {
    w: Vec<&'a str>,
    k: usize,
    /// How many signs there are, and how many of them are named
    signs: usize,
    named: usize,
    /// The last number of the first named sum takes all that follows
    grab: bool,
}
fn hold(p: &Part, least: u8) -> String {
    if p.2 < least { format!("({})", p.0) } else { p.0.clone() }
}
fn join(a: Part, sign: char, b: Part) -> Part {
    match sign {
        '+' => (format!("{} + {}", a.0, b.0), a.1 + b.1, 1),
        '-' => (format!("{} - {}", a.0, hold(&b, 2)), a.1 - b.1, 1),
        '*' => (format!("{}*{}", hold(&a, 2), hold(&b, 2)), a.1 * b.1, 2),
        _ => (format!("{}/{}", hold(&a, 2), hold(&b, 3)), a.1 / b.1, 2),
    }
}
impl Reader<'_> {
    fn eat(&mut self, words: &[&str]) -> bool {
        let there = words.iter().enumerate().all(|(j, x)| self.w.get(self.k + j) == Some(x));
        if there { self.k += words.len() }
        there
    }
    fn sum(&mut self) -> Option<Part> {
        let mut a = self.term()?;
        loop {
            let sign = if self.eat(&["plus"]) || self.eat(&["+"]) { '+' } else if self.eat(&["minus"]) || self.eat(&["-"]) { '-' } else { return Some(a) };
            self.signs += 1;
            a = join(a, sign, self.term()?);
        }
    }
    fn term(&mut self) -> Option<Part> {
        let mut a = self.factor()?;
        loop {
            let sign = if self.eat(&["times"]) || self.eat(&["multiplied", "by"]) || self.eat(&["*"]) { '*' } else if self.eat(&["divided", "by"]) || self.eat(&["over"]) || self.eat(&["/"]) { '/' } else { return Some(a) };
            self.signs += 1;
            a = join(a, sign, self.factor()?);
        }
    }
    fn factor(&mut self) -> Option<Part> {
        let a = self.plain()?;
        Some(self.powers(a))
    }
    fn powers(&mut self, mut a: Part) -> Part {
        loop {
            let n = if self.eat(&["squared"]) { 2 } else if self.eat(&["cubed"]) { 3 } else { return a };
            self.signs += 1;
            a = (format!("{}^{n}", hold(&a, 3)), a.1.powi(n), 2);
        }
    }
    fn plain(&mut self) -> Option<Part> {
        let first = self.k == 0;
        self.eat(&["the"]);
        for (name, link, sign) in [("sum", "and", '+'), ("difference", "and", '-'), ("product", "and", '*'), ("quotient", "and", '/')] {
            if !self.eat(&[name, "of"]) && !self.eat(&[name, "between"]) { continue }
            self.signs += 1;
            self.named += 1;
            let mut a = self.factor()?;
            // "the sum of 2, 3 and 4"
            while matches!(sign, '+' | '*') && self.eat(&[","]) && !self.eat(&[link]) { a = join(a, sign, self.factor()?) }
            if self.w[self.k - 1] != link && !self.eat(&[link]) { return None }
            let b = if self.grab && first { self.sum()? } else { self.plain()? };
            return Some(join(a, sign, b));
        }
        for (name, n) in [("twice", 2), ("double", 2), ("triple", 3), ("thrice", 3)] {
            if self.eat(&[name]) {
                self.signs += 1;
                let b = self.factor()?;
                return Some(join((n.to_string(), n as f64, 3), '*', b));
            }
        }
        if self.eat(&["half"]) {
            self.eat(&["of"]);
            self.signs += 1;
            let b = self.factor()?;
            return Some(join(b, '/', ("2".into(), 2.0, 3)));
        }
        for (name, n) in [("square", 2), ("cube", 3)] {
            if self.eat(&[name, "of"]) {
                self.signs += 1;
                let b = self.factor()?;
                return Some((format!("{}^{n}", hold(&b, 3)), b.1.powi(n), 2));
            }
        }
        for (name, f, n) in [(&["square", "root", "of"][..], "sqrt", 2.0), (&["sqrt", "of"], "sqrt", 2.0), (&["root", "of"], "sqrt", 2.0), (&["cube", "root", "of"], "cbrt", 3.0)] {
            if self.eat(name) {
                self.signs += 1;
                let b = self.factor()?;
                return Some((format!("{f}({})", b.0), b.1.powf(1.0 / n), 3));
            }
        }
        let x = *self.w.get(self.k)?;
        self.k += 1;
        let good = |x: &str| !x.is_empty() && x.bytes().all(|b| b.is_ascii_digit() || b == b'.') && x.starts_with(|c: char| c.is_ascii_digit());
        // "10% of the sum of 30 and 40", "2/3 of the sum"
        let part = if let Some(p) = x.strip_suffix('%').filter(|p| good(p)) { (format!("({p}/100)"), p.parse::<f64>().ok()? / 100.0, 3) } else if let Some((a, b)) = x.split_once('/').filter(|(a, b)| good(a) && good(b)) { (format!("({x})"), a.parse::<f64>().ok()? / b.parse::<f64>().ok()?, 3) } else if good(x) { (x.to_string(), x.parse().ok()?, 3) } else { return None };
        if self.eat(&["of"]) {
            if !x.contains(['%', '/']) { return None }
            self.signs += 1;
            let b = self.factor()?;
            return Some(join(part, '*', b));
        }
        (!x.ends_with('%')).then_some(part)
    }
}
pub fn read(t: &str) -> Option<Said> {
    let low = t.trim().trim_end_matches(['?', '.', ' ']).to_lowercase();
    if low.len() > 160 || !["sum ", "difference ", "product ", "quotient ", "sqrt of "].iter().any(|w| low.contains(w)) { return None }
    let low = ["what is ", "what's ", "whats ", "calculate ", "work out ", "compute ", "find "].iter().fold(low.as_str(), |t, h| t.strip_prefix(h).unwrap_or(t)).to_string();
    let low = [("a third", "1/3"), ("one third", "1/3"), ("a quarter", "1/4"), ("one quarter", "1/4"), ("three quarters", "3/4"), ("two thirds", "2/3"), ("a tenth", "1/10"), (" percent", "%"), (",", " ,")].iter().fold(low, |t, (a, b)| t.replace(a, b));
    let low = crate::story::digits(&low);
    let ask = |grab: bool| {
        let mut r = Reader { w: low.split_whitespace().collect(), k: 0, signs: 0, named: 0, grab };
        let a = r.sum()?;
        (r.k == r.w.len() && a.1.is_finite() && (r.named > 0 && r.signs > 1 || low.contains("sqrt of ") && r.signs > 1)).then_some(a)
    };
    let a = ask(false)?;
    let other = ask(true).filter(|b| (b.1 - a.1).abs() > 1e-9 * a.1.abs().max(1.0));
    Some((a.0, other.map(|b| format!("What is named first was worked out first. If the words at the end belong to the last number alone, write {}", b.0))))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn what_is_named_holds_together() {
        for (q, a, b) in [
            ("twice the sum of 3 and 4", "2*(3 + 4)", ""), ("half of the sum of 3 and 5", "(3 + 5)/2", ""), ("What is the square of the sum of 3 and 4?", "(3 + 4)^2", ""),
            ("10 minus the sum of 3 and 4", "10 - (3 + 4)", ""), ("the sum of 3 and 4 times 2", "(3 + 4)*2", "3 + 4*2"), ("the sum of 3 and 4 squared", "(3 + 4)^2", "3 + 4^2"), ("the sum of 3 and 4 plus 2", "3 + 4 + 2", ""),
            ("the product of 2 and the sum of 3 and 4", "2*(3 + 4)", ""), ("three times the difference between 9 and 4", "3*(9 - 4)", ""), ("20 divided by the sum of 3 and 2", "20/(3 + 2)", ""), ("a third of the sum of 3 and 6", "(1/3)*(3 + 6)", ""),
            ("10% of the sum of 30 and 40", "(10/100)*(30 + 40)", ""), ("sqrt of 144 plus 5", "sqrt(144) + 5", ""), ("the difference between 10 and the sum of 3 and 2", "10 - (3 + 2)", ""), ("twice the sum of 1, 2 and 3", "2*(1 + 2 + 3)", ""),
            ("the product of 6 and 7 plus 8", "6*7 + 8", "6*(7 + 8)"),
        ] {
            let (x, note) = read(q).unwrap_or_default();
            assert_eq!(x, a, "{q}");
            assert!(note.as_deref().map_or(b.is_empty(), |n| !b.is_empty() && n.ends_with(&format!("write {b}"))), "{q}: {note:?}");
        }
        for q in ["the sum of 3 and 4", "sum of 5 and 6 mod 7", "the sum of the first 10 odd numbers", "twice the sum", "the sum of 3 m and 4 cm times 2", "sum of 1/n^2", "the difference between a virus and a bacterium", "twice the sum of 3", "the sum of 3 and 4 is 7"] {
            assert_eq!(read(q), None, "{q}");
        }
    }
}
