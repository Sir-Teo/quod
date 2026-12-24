//! A column that is worked out from others: `price * amount`, `(max - min) / 2`, `weight divided by height^2`.
use crate::base::*;
use quod_area::tables::Table;
use quod_area::unit::{self, quantity};
use quod_area::{say, Cx, No, Say, R};
use quod_expr::Expr;
use quod_num::Rat;

#[derive(Debug, Clone, PartialEq)]
pub enum Sum {
    Number(Rat),
    Column(usize),
    Op(char, Box<[Sum; 2]>),
}
/// Numbers, names and signs, with the words that people say for signs.
fn tokens(t: &str) -> Vec<String> {
    let mut v: Vec<String> = vec![];
    let mut open = false;
    for c in t.chars() {
        let glue = c.is_alphanumeric() || c == '_' || c == '.';
        if glue && open {
            if let Some(l) = v.last_mut() { l.push(c) }
        } else if !c.is_whitespace() {
            v.push(match c { '×' | '·' => '*', '÷' | ':' => '/', '−' | '–' => '-', c => c }.to_string());
        }
        open = glue;
    }
    let mut out: Vec<String> = vec![];
    for w in v {
        let w = match plain(&w).as_str() { "times" | "multiplied" | "x" => "*", "plus" => "+", "minus" => "-", "divided" | "over" => "/", "by" if matches!(out.last().map(String::as_str), Some("*" | "/")) => continue, "squared" => { out.push("^".into()); "2" } _ => &w }.to_string();
        out.push(w);
    }
    out
}
struct Reader<'t> {
    t: &'t Table,
    w: Vec<String>,
    k: usize,
    deep: usize,
}
impl Reader<'_> {
    fn is(&mut self, signs: &str) -> Option<char> {
        let c = self.w.get(self.k).filter(|w| w.len() == 1 && signs.contains(&w[..]))?.chars().next();
        self.k += 1;
        c
    }
    fn chain(&mut self, signs: &str, next: fn(&mut Self) -> Result<Sum, Say>) -> Result<Sum, Say> {
        let mut a = next(self)?;
        while let Some(c) = self.is(signs) {
            a = Sum::Op(c, Box::new([a, next(self)?]));
        }
        Ok(a)
    }
    fn all(&mut self) -> Result<Sum, Say> {
        self.chain("+-", |r| r.chain("*/", Self::power))
    }
    fn power(&mut self) -> Result<Sum, Say> {
        if self.is("-").is_some() {
            self.deeper()?;
            return Ok(Sum::Op('-', Box::new([Sum::Number(Rat::zero()), self.power()?])));
        }
        let a = self.one()?;
        if self.is("^").is_none() {
            return Ok(a);
        }
        match self.w.get(self.k).and_then(|w| w.parse::<i64>().ok()).filter(|n| (1..=9).contains(n)) {
            Some(n) => { self.k += 1; Ok(Sum::Op('^', Box::new([a, Sum::Number(Rat::from(n))]))) }
            None => Err("A power here is a whole number from 1 to 9".into()),
        }
    }
    fn deeper(&mut self) -> Result<(), Say> {
        self.deep += 1;
        if self.deep > 60 { Err("This formula is nested too deeply".into()) } else { Ok(()) }
    }
    fn one(&mut self) -> Result<Sum, Say> {
        if self.is("(").is_some() {
            self.deeper()?;
            let a = self.all()?;
            return if self.is(")").is_some() { Ok(a) } else { Err("A bracket is never closed".into()) };
        }
        let left = self.w.len() - self.k;
        // The longest run of words that names a column
        for n in (1..=left.min(6)).rev() {
            let words = &self.w[self.k..self.k + n];
            if !words[n - 1].contains(char::is_alphanumeric) { continue }
            if let Some(c) = named(self.t, &words.join(" ")).or_else(|| named(self.t, &words.concat())) {
                self.k += n;
                return Ok(Sum::Column(c));
            }
        }
        match self.w.get(self.k) {
            None => Err("The formula stops where a number or a column is needed".into()),
            Some(w) => match unit::exact(w).and_then(|e| e.as_rat()) {
                Some(r) => {
                    self.k += 1;
                    Ok(Sum::Number(if self.is("%").is_some() { &r / &Rat::from(100) } else { r }))
                }
                None => Err(say!("{w} is neither a number nor a column of this table. It has {names}", w = shown(w), names = names(self.t))),
            },
        }
    }
}
pub fn read(t: &Table, text: &str) -> Result<Sum, Say> {
    if text.len() > 2000 {
        return Err("This formula is too long".into());
    }
    let mut r = Reader { t, w: tokens(text), k: 0, deep: 0 };
    let s = r.all()?;
    match r.w.get(r.k) {
        Some(w) => Err(say!("After a part of the formula, {w} has no meaning. A formula looks like price * amount", w = shown(w))),
        None => Ok(s),
    }
}
impl Sum {
    pub fn columns(&self, v: &mut Vec<usize>) {
        match self {
            Sum::Column(c) if !v.contains(c) => v.push(*c),
            Sum::Op(_, a) => a.iter().for_each(|x| x.columns(v)),
            _ => {}
        }
    }
    /// The unit that the result has; numbers without one take the unit of what they are added to.
    fn unit(&self, cx: &Cx, t: &Table) -> R<Option<String>> {
        let bad = |a: &str, b: &str| cx.refuse(No::Input, say!("The units {a} and {b} cannot be put together here", a, b));
        Ok(match self {
            Sum::Number(_) => None,
            Sum::Column(c) => Some(t.columns[*c].unit.clone()).filter(|u| !u.is_empty()),
            Sum::Op(op, a) => {
                let (x, y) = (a[0].unit(cx, t)?, a[1].unit(cx, t)?);
                match (op, x, y) {
                    ('+' | '-', Some(x), Some(y)) if x != y => return bad(&x, &y),
                    ('+' | '-', x, y) => x.or(y),
                    ('/', Some(x), Some(y)) if x == y => None,
                    ('^', x, _) => match (x, &a[1]) { (Some(x), Sum::Number(n)) if !n.is_one() => { if x.contains(['*', '/', '^']) { return bad(&x, "a power") } Some(format!("{x}^{n}")) } (x, _) => x },
                    ('*', Some(x), Some(y)) => Some(format!("{x}*{y}")),
                    // a/(b*c) is a/b/c
                    ('/', x, Some(y)) if !y.contains('/') => Some(format!("{}/{}", x.unwrap_or("1".into()), y.replace('*', "/"))),
                    ('/', _, Some(y)) => return bad("a number", &format!("1/({y})")),
                    (_, x, y) => x.or(y),
                }
            }
        })
    }
    /// The value for a row. Nothing if a value is missing or would be divided by 0.
    fn at(&self, v: &[Option<Vec<Option<Rat>>>], k: usize) -> Option<Rat> {
        Some(match self {
            Sum::Number(r) => r.clone(),
            Sum::Column(c) => v[*c].as_ref()?[k].clone()?,
            Sum::Op(op, a) => {
                let (x, y) = (a[0].at(v, k)?, a[1].at(v, k)?);
                match op { '+' => &x + &y, '-' => &x - &y, '*' => &x * &y, '^' => x.pow(y.to_i64()?), _ if y.is_zero() => return None, _ => &x / &y }
            }
        })
    }
    pub fn all(&self, cx: &mut Cx, t: &Table) -> R<Vec<Expr>> {
        let mut used = vec![];
        self.columns(&mut used);
        if let Some(c) = used.iter().map(|c| &t.columns[*c]).find(|c| c.kind != "number") {
            return cx.refuse(No::Input, say!("The column {name} holds no numbers to work with", name = c.name));
        }
        let unit = self.unit(cx, t)?.unwrap_or_default();
        if !unit.is_empty() && unit::unit(&unit).is_none() {
            return cx.refuse(No::Unsupported, say!("The result would have the unit {unit}, which is not known here", unit));
        }
        let _room = cx.room(80 * (t.rows * (used.len() + 1)) as u64)?;
        let v: Vec<Option<Vec<Option<Rat>>>> = t.columns.iter().enumerate().map(|(j, c)| used.contains(&j).then(|| (0..t.rows).map(|k| c.values.at(k).filter(|_| !c.missing(k)).and_then(|e| exactly(&e))).collect())).collect();
        let r: Vec<Option<Rat>> = (0..t.rows).map(|k| self.at(&v, k)).collect();
        let whole = r.iter().flatten().all(Rat::is_int);
        Ok(r.into_iter().map(|x| x.map_or_else(missing, |x| quantity(if whole { Expr::rat(x) } else { Expr::real(x.to_f64()) }, &unit))).collect())
    }
}
