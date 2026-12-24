//! Numbers as text: so many digits, so many places, groups of three, powers of ten.
use quod_area::layout::{Boxes, Grid, Side};
use quod_expr::{Expr, Node};
use quod_num::{Int, Rat};

/// The digits of a number and where its point stands: 0.d1 d2 d3 ... times ten to `point`. No digits is 0.
#[derive(Clone, Debug, PartialEq)]
pub struct Digits {
    pub below: bool,
    pub d: Vec<u8>,
    pub point: i32,
}
impl Digits {
    /// The first digits, at least `n` of them if there are so many. None is rounded, so that whoever cuts them rounds once.
    /// A machine number has the digits that it is printed with, so 2.675 is no 2.67499999.
    pub fn of(e: &Expr, n: usize) -> Option<Digits> {
        match e.node() {
            Node::Int(n) => Some(Digits::read(&n.to_string())),
            Node::Real(x) => x.is_finite().then(|| Digits::read(&format!("{x:e}"))),
            Node::Rat(r) => Digits::divided(r, n),
            // No more than are known
            Node::Dec(r, known) => Some(Digits::divided(r, *known as usize)?.keep(*known as i32)),
            _ => None,
        }
    }
    /// By long division, as on paper.
    fn divided(r: &Rat, n: usize) -> Option<Digits> {
        if let Some(d) = Digits::exact(r) { return Some(d) }
        // So many places that the first `n` digits other than 0 are among them
        let before = (r.den().bits() as f64 - r.num().bits() as f64) * std::f64::consts::LOG10_2;
        let k = (n as i64 + 2 + before.ceil() as i64).max(0);
        let (q, _) = (r.num() * &Int::from(10).try_pow(k as u64)?).divrem(r.den());
        Some(Digits::read(&format!("{q}e-{k}")))
    }
    /// All digits of a number whose decimal ends within a hundred places.
    fn exact(r: &Rat) -> Option<Digits> {
        let (ten, mut x) = (Rat::frac(10, 1), r.clone());
        for k in 0..=100 {
            if x.is_int() {
                return Some(Digits::read(&format!("{}e-{k}", x.num())));
            }
            x = x.try_mul(&ten)?;
        }
        None
    }
    fn read(t: &str) -> Digits {
        let (t, below) = t.strip_prefix('-').map_or((t, false), |t| (t, true));
        let (m, e) = t.split_once('e').unwrap_or((t, "0"));
        let (w, f) = m.split_once('.').unwrap_or((m, ""));
        let d: Vec<u8> = w.bytes().chain(f.bytes()).filter(u8::is_ascii_digit).map(|c| c - b'0').collect();
        let from = d.iter().position(|c| *c > 0).unwrap_or(d.len());
        Digits { below, point: w.len() as i32 + e.parse::<i32>().unwrap_or(0) - from as i32, d: d[from..].to_vec() }.short()
    }
    fn short(mut self) -> Digits {
        while self.d.last() == Some(&0) { self.d.pop(); }
        if self.d.is_empty() { (self.point, self.below) = (1, false) }
        self
    }
    /// At most `n` digits; a half goes away from 0, as at school.
    pub fn keep(mut self, n: i32) -> Digits {
        if n < 0 { return Digits { below: false, d: vec![], point: 1 } }
        let n = n as usize;
        if n >= self.d.len() { return self }
        let up = self.d[n] >= 5;
        self.d.truncate(n);
        if up {
            let mut k = n;
            loop {
                if k == 0 { self.d.insert(0, 1); self.point += 1; break }
                k -= 1;
                if self.d[k] < 9 { self.d[k] += 1; break }
                self.d[k] = 0;
            }
        }
        self.short()
    }
    /// The digits before the point and at least `f` after it.
    fn split(&self, f: usize) -> (String, String) {
        let at = |k: i32| if k >= 0 { self.d.get(k as usize).copied().unwrap_or(0) } else { 0 };
        let w: String = (0..self.point.max(0)).map(|k| (b'0' + at(k)) as char).collect();
        let n = (self.d.len() as i32 - self.point).max(f as i32);
        (if w.is_empty() || self.d.is_empty() { "0".into() } else { w }, (0..n).map(|k| if self.d.is_empty() { '0' } else { (b'0' + at(k + self.point)) as char }).collect())
    }
}
/// What the forms and their options ask for.
#[derive(Clone, Debug)]
pub struct Form {
    pub name: &'static str,
    /// So many digits in all.
    pub n: Option<usize>,
    /// So many after the point, filled up with zeros.
    pub f: Option<usize>,
    pub block: [usize; 2],
    pub between: [String; 2],
    pub point: String,
    pub fill: [String; 2],
    pub signs: [String; 2],
    /// Never a power of ten.
    pub plain: bool,
}
pub const FORMS: &[&str] = &["NumberForm", "ScientificForm", "EngineeringForm", "DecimalForm", "PercentForm", "PaddedForm", "AccountingForm"];
impl Form {
    pub fn read(e: &Expr) -> Result<(Expr, Form), String> {
        let h = e.head_name().unwrap_or("");
        let name = FORMS.iter().find(|f| **f == h).copied().ok_or("This is no form of a number")?;
        let (a, o) = quod_area::layout::options(e);
        let mut f = Form { name, n: None, f: None, block: [0; 2], between: [",".into(), " ".into()], point: ".".into(), fill: ["".into(), "0".into()], signs: ["-".into(), "".into()], plain: name == "DecimalForm" || name == "PercentForm" };
        let count = |e: &Expr| e.as_i64().filter(|n| (0..=1000).contains(n)).map(|n| n as usize);
        let how = || format!("{name} takes a number of digits, {name}[x, 4], or that and the places after the point, {name}[x, {{6, 2}}]");
        let x = match &a[..] {
            [x] => x,
            [x, n] => {
                match n.args_of("List") {
                    Some([n, p]) => (f.n, f.f) = (Some(count(n).filter(|n| *n > 0).ok_or_else(how)?), Some(count(p).ok_or_else(how)?)),
                    _ => f.n = Some(count(n).filter(|n| *n > 0).ok_or_else(how)?),
                }
                x
            }
            _ => return Err(how()),
        };
        let text = |e: &Expr| e.as_str().map(String::from);
        let two = |e: &Expr| e.args_of("List").filter(|l| l.len() == 2).and_then(|l| Some([text(&l[0])?, text(&l[1])?]));
        for (k, v) in &o {
            let not = |can: &str| format!("{k} can be {can} in {name}, and not {v}");
            match k.as_str() {
                "DigitBlock" => f.block = match (count(v), v.args_of("List")) { (Some(n), _) => [n; 2], (_, Some([a, b])) => [a, b].map(|e| count(e).unwrap_or(0)), _ if v.is_sym("Infinity") => [0; 2], _ => return Err(not("a number such as 3")) },
                "NumberSeparator" => f.between = text(v).map(|t| [t, String::new()]).or(two(v)).ok_or_else(|| not("a text such as \",\""))?,
                "NumberPoint" => f.point = text(v).ok_or_else(|| not("a text such as \",\""))?,
                "NumberPadding" => f.fill = two(v).filter(|p| p.iter().all(|t| t.chars().count() <= 1)).ok_or_else(|| not("{\" \", \"0\"}"))?,
                "NumberSigns" => f.signs = two(v).ok_or_else(|| not("{\"-\", \"+\"}"))?,
                "ExponentFunction" if v.args_of("Function").is_some_and(|b| b.last().is_some_and(|b| b.is_sym("Null"))) => f.plain = true,
                "ExponentFunction" if v.is_sym("Automatic") => {}
                _ => return Err(format!("The option {k} of {name} is not supported yet{}. These are: DigitBlock, NumberSeparator, NumberPoint, NumberPadding, NumberSigns", if k == "ExponentFunction" { " with this value; (Null &) is, for no power of ten" } else { "" })),
            }
        }
        if name == "PaddedForm" && f.n.is_none() { return Err(how()) }
        Ok((x.clone(), f))
    }
    fn grouped(&self, w: &str, f: &str) -> String {
        let mut o = String::new();
        for (k, c) in w.chars().enumerate() {
            if k > 0 && self.block[0] > 0 && (w.len() - k) % self.block[0] == 0 { o += &self.between[0] }
            o.push(c);
        }
        if !f.is_empty() { o += &self.point }
        for (k, c) in f.chars().enumerate() {
            if k > 0 && self.block[1] > 0 && k % self.block[1] == 0 { o += &self.between[1] }
            o.push(c);
        }
        o
    }
    /// The number, and the power of ten behind it if it has one.
    pub fn write(&self, e: &Expr) -> Option<(String, Option<i32>)> {
        let whole = e.as_int().is_some();
        // Six digits, as machine numbers are shown, if nobody says how many. Whole numbers keep all of theirs
        let n = self.n.unwrap_or(6);
        let mut all = Digits::of(e, n)?;
        if self.name == "PercentForm" { all.point += 2 * i32::from(!all.d.is_empty()) }
        let sized = matches!(self.name, "ScientificForm" | "EngineeringForm");
        let free = whole && (self.n.is_none() || !sized);
        let cut = |x: &Digits| if free { x.clone() } else { x.clone().keep(n as i32) };
        let e10 = cut(&all).point - 1;
        let powers = !all.d.is_empty() && !self.plain && (sized || !whole && self.name != "PaddedForm" && self.name != "AccountingForm" && !(-5..=5).contains(&e10));
        let step = if self.name == "EngineeringForm" { 3 } else { 1 };
        let mut exp = powers.then(|| e10.div_euclid(step) * step);
        all.point -= exp.unwrap_or(0);
        // Rounded once, to whatever is fewer, the digits or the places: 2.4449 to {4, 2} is 2.44
        let rounded = |x: &Digits| match self.f { Some(f) if !whole || sized => { let places = x.point.saturating_add(f as i32); x.clone().keep(if free { places } else { places.min(n as i32) }) } _ => cut(x) };
        let mut x = rounded(&all);
        // 9.999 to one place is 1.0 × 10^1 and no 10.0 × 10^0
        if let Some(k) = exp.as_mut().filter(|_| x.point > step) { *k += step; all.point -= step; x = rounded(&all) }
        let fixed = if whole && !sized { 0 } else { self.f.unwrap_or(0) };
        let (w, mut f) = x.split(fixed);
        // The places that are filled up may have another sign than 0
        if self.fill[1] != "0" { let real = (x.d.len() as i32 - x.point).max(0) as usize; f = f.chars().enumerate().map(|(k, c)| if k < real { c.to_string() } else { self.fill[1].clone() }).collect() }
        let mut t = self.grouped(&w, &f);
        let below = x.below && !x.d.is_empty();
        if self.name == "PaddedForm" || !self.fill[0].is_empty() {
            // One place for the sign, one for each digit
            let want = self.n.unwrap_or(0) + usize::from(fixed > 0);
            let left = want.saturating_sub(w.len() + f.chars().count() + usize::from(!f.is_empty()));
            let c = if self.fill[0].is_empty() { " " } else { &self.fill[0] };
            let sign = self.signs[usize::from(!below)].clone();
            let sign = if sign.is_empty() && self.name == "PaddedForm" { " ".into() } else { sign };
            t = if c == " " { format!("{}{sign}{t}", " ".repeat(left)) } else { format!("{sign}{}{t}", c.repeat(left)) };
        } else if below && self.name == "AccountingForm" {
            t = format!("({t})");
        } else {
            t = format!("{}{t}", self.signs[usize::from(!below)]);
        }
        if self.name == "PercentForm" { t += "%" }
        Some((t, exp))
    }
    fn one(&self, e: &Expr) -> Option<Boxes> {
        let (t, exp) = self.write(e)?;
        let b = Boxes::Text(match exp { None => t, Some(_) => format!("{t} × 10") });
        let b = match exp { None => b, Some(k) => Boxes::Above(Box::new(b), Box::new(Boxes::Text(k.to_string()))) };
        Some(if self.name == "PaddedForm" { Boxes::Look(quod_area::layout::Look { mono: true, ..Default::default() }, Box::new(b)) } else { b })
    }
    /// Every number in it, in lists and in tables of numbers.
    pub fn show(&self, e: &Expr) -> Boxes {
        if let Some(b) = self.one(e) {
            return b;
        }
        let Some(l) = e.args_of("List") else {
            // Within a formula the numbers are rounded, and the formula stays one
            let rounded = |x: &Expr| x.as_real().and_then(|_| format!("{}e0", self.plain_digits(x)?).parse().ok()).map(Expr::real);
            return Boxes::Of(e.rebuild_with(&rounded, &mut |t| t));
        };
        if !l.is_empty() && l.iter().all(|r| r.args_of("List").is_some_and(|r| r.iter().all(|x| !x.is_list()))) {
            return Boxes::Grid(Grid { sides: vec![Side::Right], ..Grid::of(l.iter().map(|r| r.args().iter().map(|x| self.show(x)).collect()).collect()) });
        }
        let mut row = vec![Boxes::Text("{".into())];
        for (k, x) in l.iter().enumerate() {
            if k > 0 { row.push(Boxes::Text(", ".into())) }
            row.push(self.show(x));
        }
        row.push(Boxes::Text("}".into()));
        super::close(row)
    }
    fn plain_digits(&self, e: &Expr) -> Option<String> {
        let (w, f) = Digits::of(e, 0)?.keep(self.n.unwrap_or(6) as i32).split(1);
        Some(format!("{}{w}.{f}", if e.as_real()? < 0.0 { "-" } else { "" }))
    }
}
/// 1234567.891 as 1,234,567.891; nothing is rounded.
pub fn commas(e: &Expr) -> Option<String> {
    let x = match e.as_rat() { Some(r) => Digits::exact(&r)?, None => Digits::of(e, 0)? };
    let (w, f) = x.split(0);
    let form = Form { name: "NumberForm", n: None, f: None, block: [3, 0], between: [",".into(), "".into()], point: ".".into(), fill: ["".into(), "0".into()], signs: ["-".into(), "".into()], plain: true };
    Some(format!("{}{}", if x.below { "-" } else { "" }, form.grouped(&w, &f)))
}
