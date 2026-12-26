//! A table of cells and the working out of it: every cell once, after those that it needs, and circles by their names.
use crate::parse::{formula, name, Cell, Lit, Op, COLS, F};
use crate::value::{dated, number, typed, Fault, Look, N, V};
use quod_area::{say, Say};
use quod_expr::Expr;

#[derive(Clone, Debug)]
pub enum What {
    Is(V),
    Formula(F),
    /// What begins with = and is no formula, and why.
    Odd(String, Say),
}
#[derive(Clone, Debug, Default)]
pub struct Sheet {
    pub rows: Vec<Vec<What>>,
}
const NONE: What = What::Is(V::Empty);
/// Cells of one sheet, with the empty ones in between.
pub const MOST: usize = 200_000;
pub type Place = (usize, usize);

pub fn what(t: &str) -> What {
    match t.trim_start().strip_prefix('=') {
        Some(f) if !f.trim().is_empty() => match formula(f) { Ok(f) => What::Formula(f), Err(e) => What::Odd(t.trim().into(), e) },
        _ => What::Is(typed(t)),
    }
}
impl What {
    pub fn expr(&self) -> Expr {
        // A text that begins with = keeps a sign in front that says so
        match self { What::Is(V::Text(t)) if t.starts_with('=') || t.starts_with("'=") => Expr::str(format!("'{t}")), What::Is(v) => v.expr(), What::Formula(f) => Expr::str(f.text()), What::Odd(t, _) => Expr::str(t.as_str()) }
    }
    pub fn of(e: &Expr) -> Option<What> {
        match e.as_str() { Some(t) if t.starts_with('=') && t.len() > 1 => Some(what(t)), Some(t) if t.starts_with("'=") || t.starts_with("''=") => Some(What::Is(V::Text(t[1..].into()))), _ => V::of(e).map(What::Is) }
    }
    /// As it is written into a file.
    pub fn typed(&self) -> String {
        match self { What::Is(V::Text(t)) if !matches!(typed(t), V::Text(_)) || t.starts_with('=') => format!("'{t}"), What::Is(v) => v.typed(), What::Formula(f) => f.text(), What::Odd(t, _) => t.clone() }
    }
}
impl Sheet {
    pub fn of(e: &Expr) -> Option<Sheet> {
        let rows = e.args_of("Sheet").filter(|a| a.len() == 1)?[0].args_of("List")?.iter().map(|r| r.args_of("List")?.iter().map(What::of).collect()).collect::<Option<Vec<Vec<What>>>>()?;
        let wide = rows.iter().map(Vec::len).max().unwrap_or(0);
        (wide <= COLS && rows.len() * wide <= MOST).then_some(Sheet { rows })
    }
    pub fn expr(&self) -> Expr {
        let wide = self.wide();
        Expr::call("Sheet", vec![Expr::list(self.rows.iter().map(|r| Expr::list((0..wide).map(|c| r.get(c).unwrap_or(&NONE).expr()).collect())).collect())])
    }
    pub fn wide(&self) -> usize {
        self.rows.iter().map(Vec::len).max().unwrap_or(0)
    }
    pub fn at(&self, r: usize, c: usize) -> &What {
        self.rows.get(r).and_then(|r| r.get(c)).unwrap_or(&NONE)
    }
    pub fn set(&mut self, r: usize, c: usize, w: What) -> bool {
        if (r + 1).max(self.rows.len()) * (c + 1).max(self.wide()) > MOST { return false }
        if self.rows.len() <= r { self.rows.resize(r + 1, vec![]) }
        if self.rows[r].len() <= c { self.rows[r].resize(c + 1, NONE) }
        self.rows[r][c] = w;
        true
    }
    /// Without empty rows and columns at the end.
    pub fn trim(&mut self) {
        let empty = |w: &What| matches!(w, What::Is(V::Empty));
        for r in &mut self.rows { while r.last().is_some_and(empty) { r.pop(); } }
        while self.rows.last().is_some_and(Vec::is_empty) { self.rows.pop(); }
    }
    pub fn formulas(&self) -> impl Iterator<Item = (Place, &F)> {
        self.rows.iter().enumerate().flat_map(|(r, v)| v.iter().enumerate().filter_map(move |(c, w)| match w { What::Formula(f) => Some(((r, c), f)), _ => None }))
    }
    /// The used cells of a range.
    pub fn used(&self, a: &Cell, b: &Cell) -> (usize, usize) {
        ((b.row + 1).min(self.rows.len()).saturating_sub(a.row), (b.col + 1).min(self.wide()).saturating_sub(a.col))
    }
}

/// A block of values. What lies behind `v`, row after row and `have.1` wide, is empty.
#[derive(Clone, Debug)]
pub struct Grid {
    pub rows: usize,
    pub cols: usize,
    pub have: Place,
    pub v: Vec<V>,
}
#[derive(Clone, Debug)]
pub enum A {
    One(V),
    Many(Grid),
}
impl Grid {
    pub fn at(&self, r: usize, c: usize) -> V {
        if r < self.have.0 && c < self.have.1 { self.v[r * self.have.1 + c].clone() } else { V::Empty }
    }
    pub fn column(v: Vec<V>) -> Grid {
        Grid { rows: v.len(), cols: 1, have: (v.len(), 1), v }
    }
    /// One row or one column as a list, as long as it is.
    pub fn len(&self) -> usize {
        self.rows * self.cols
    }
    pub fn nth(&self, k: usize) -> V {
        if self.cols == 1 { self.at(k, 0) } else { self.at(k / self.cols, k % self.cols) }
    }
    /// As far as something stands in it.
    pub fn full(&self) -> usize {
        if self.cols == 1 { self.have.0 } else if self.rows == 1 { self.have.1 } else { self.len().min(self.have.0 * self.cols) }
    }
}
impl A {
    pub fn grid(self) -> Grid {
        match self { A::Many(g) => g, A::One(v) => Grid { rows: 1, cols: 1, have: (1, 1), v: vec![v] } }
    }
}

/// How many cells may be looked at for one sheet.
const STEPS: u64 = 30_000_000;
pub struct Engine<'a> {
    pub sheet: &'a Sheet,
    pub vals: Vec<Vec<Option<V>>>,
    /// Why there is a fault, with the cell that is being worked out.
    pub said: Vec<(Option<Place>, Say)>,
    pub circles: Vec<Vec<Place>>,
    pub steps: u64,
    pub here: Option<Place>,
}
impl<'a> Engine<'a> {
    pub fn new(sheet: &'a Sheet) -> Engine<'a> {
        Engine { sheet, vals: sheet.rows.iter().map(|r| vec![None; r.len()]).collect(), said: vec![], circles: vec![], steps: 0, here: None }
    }
    pub fn tired(&self) -> bool {
        self.steps > STEPS
    }
    pub fn fault(&mut self, f: Fault, s: Say) -> V {
        if self.said.len() < 200 && !self.said.iter().any(|x| x.0 == self.here && x.1 == s) { self.said.push((self.here, s)) }
        V::Fault(f)
    }
    /// The formula cells that this formula needs.
    fn needs(&mut self, f: &F) -> Vec<Place> {
        let mut v = vec![];
        let s = self.sheet;
        let steps = &mut self.steps;
        f.each(&mut |f| match f {
            F::Cell(c) if matches!(s.at(c.row, c.col), What::Formula(_)) => v.push((c.row, c.col)),
            F::Range(a, b) => {
                let (n, m) = s.used(a, b);
                *steps += (n * m) as u64;
                if *steps <= STEPS { for r in a.row..a.row + n { for c in a.col..a.col + m { if matches!(s.at(r, c), What::Formula(_)) { v.push((r, c)) } } } }
            }
            _ => {}
        });
        v
    }
    /// Works out a cell and before it all that it needs. The way back is kept in a list, so that a column of ten thousand
    /// cells that each need the one above does not run out of stack.
    pub fn ready(&mut self, at: Place) {
        let sheet = self.sheet;
        let open = |s: &Self, p: Place| s.vals.get(p.0).and_then(|r| r.get(p.1)).is_some_and(Option::is_none);
        if !open(self, at) { return }
        let mut on = std::collections::HashSet::new();
        let mut way: Vec<(Place, Vec<Place>)> = vec![(at, vec![])];
        let mut fresh = true;
        while let Some((p, need)) = way.last_mut() {
            let p = *p;
            if self.tired() { return }
            if fresh {
                match sheet.at(p.0, p.1) {
                    What::Is(v) => { self.vals[p.0][p.1] = Some(v.clone()); way.pop(); fresh = false; continue }
                    What::Odd(_, s) => { self.here = Some(p); let v = self.fault(Fault::Name, s.clone()); self.vals[p.0][p.1] = Some(v); way.pop(); fresh = false; continue }
                    What::Formula(f) => { *need = self.needs(f); on.insert(p); }
                }
            }
            fresh = false;
            let Some((_, need)) = way.last_mut() else { return };
            if let Some(q) = need.pop() {
                if on.contains(&q) {
                    // Everything from there to here hangs together
                    let k = way.iter().position(|w| w.0 == q).unwrap_or(0);
                    let ring: Vec<Place> = way[k..].iter().map(|w| w.0).collect();
                    for r in &ring { self.vals[r.0][r.1] = Some(V::Fault(Fault::Circle)) }
                    if self.circles.len() < 20 { self.circles.push(ring) }
                } else if open(self, q) {
                    way.push((q, vec![]));
                    fresh = true;
                }
                continue;
            }
            way.pop();
            on.remove(&p);
            if open(self, p) {
                if let What::Formula(f) = sheet.at(p.0, p.1) {
                    self.here = Some(p);
                    let v = self.one(f);
                    self.vals[p.0][p.1] = Some(if matches!(v, V::Empty) { V::int(0) } else { v });
                }
            }
        }
        self.here = None;
    }
    pub fn all(&mut self) {
        for r in 0..self.sheet.rows.len() { for c in 0..self.sheet.rows[r].len() { self.ready((r, c)) } }
    }
    pub fn get(&self, r: usize, c: usize) -> V {
        self.vals.get(r).and_then(|v| v.get(c)).cloned().flatten().unwrap_or(V::Empty)
    }
    /// A formula that stands in no cell.
    pub fn alone(&mut self, f: &F) -> A {
        for p in self.needs(f) { self.ready(p) }
        self.here = None;
        self.eval(f)
    }
    pub fn one(&mut self, f: &F) -> V {
        match self.eval(f) {
            A::One(v) => v,
            A::Many(g) if g.len() == 1 => g.at(0, 0),
            A::Many(g) => self.fault(Fault::Value, say!("This gives {n} values, and a cell holds one", n = g.len() as i64)),
        }
    }
    fn constant(&self, r: usize, c: usize) -> V {
        match self.sheet.at(r, c) { What::Is(v) => v.clone(), _ => self.get(r, c) }
    }
    pub fn eval(&mut self, f: &F) -> A {
        self.steps += 1;
        match f {
            F::Const(Lit(v)) => A::One(v.clone()),
            F::Nothing => A::One(V::Empty),
            F::Cell(c) => A::One(self.constant(c.row, c.col)),
            F::Range(a, b) => {
                let have = self.sheet.used(a, b);
                self.steps += (have.0 * have.1) as u64;
                if self.tired() { return A::One(V::Fault(Fault::Number)) }
                let v = (0..have.0).flat_map(|r| (0..have.1).map(move |c| (r, c))).map(|(r, c)| self.constant(a.row + r, a.col + c)).collect();
                A::Many(Grid { rows: b.row + 1 - a.row, cols: b.col + 1 - a.col, have, v })
            }
            F::Array(r) => {
                let v: Vec<V> = r.iter().flatten().map(|f| self.one(f)).collect();
                A::Many(Grid { rows: r.len(), cols: r[0].len(), have: (r.len(), r[0].len()), v })
            }
            F::Neg(x) => { let x = self.eval(x); self.over(x, A::One(V::Empty), &mut |e, v, _| match e.num(&v) { Ok((n, l)) => V::Num(n.neg(), l), Err(f) => f }) }
            F::Percent(x) => { let x = self.eval(x); self.over(x, A::One(V::Empty), &mut |e, v, _| match e.num(&v) { Ok((n, _)) => n.div(&N::int(100)).map_or(V::Fault(Fault::Div), V::n), Err(f) => f }) }
            F::Two(op, x, y) => { let (x, y) = (self.eval(x), self.eval(y)); let op = *op; self.over(x, y, &mut |e, x, y| e.two(op, x, y)) }
            F::Call(n, a) => self.call(n, a),
        }
    }
    /// Value by value where one of the two is a block.
    fn over(&mut self, x: A, y: A, f: &mut dyn FnMut(&mut Self, V, V) -> V) -> A {
        if let (A::One(x), A::One(y)) = (&x, &y) { return A::One(f(self, x.clone(), y.clone())) }
        let size = |a: &A| match a { A::Many(g) => (g.rows, g.cols, g.have), _ => (1, 1, (1, 1)) };
        let (p, q) = (size(&x), size(&y));
        let (rows, cols) = (p.0.max(q.0), p.1.max(q.1));
        // Whole columns only as far as they are used
        let have = (p.2.0.max(q.2.0).min(rows), p.2.1.max(q.2.1).min(cols));
        let fits = |s: (usize, usize, Place)| (s.0 == rows || s.0 == 1) && (s.1 == cols || s.1 == 1);
        if !fits(p) || !fits(q) { return A::One(self.fault(Fault::Value, say!("Blocks of {a} by {b} and {c} by {d} cells do not fit together", a = p.0 as i64, b = p.1 as i64, c = q.0 as i64, d = q.1 as i64))) }
        let at = |a: &A, r: usize, c: usize| match a { A::One(v) => v.clone(), A::Many(g) => g.at(if g.rows == 1 { 0 } else { r }, if g.cols == 1 { 0 } else { c }) };
        self.steps += (have.0 * have.1) as u64;
        let mut v = Vec::with_capacity(have.0 * have.1);
        for r in 0..have.0 { for c in 0..have.1 { v.push(f(self, at(&x, r, c), at(&y, r, c))) } }
        A::Many(Grid { rows, cols, have, v })
    }
    /// A value as a number: an empty cell is 0, TRUE is 1, and a text that is a number counts as one.
    pub fn num(&mut self, v: &V) -> Result<(N, Look), V> {
        match v {
            V::Num(n, l) => Ok((n.clone(), *l)),
            V::Empty => Ok((N::int(0), Look::Plain)),
            V::Bool(b) => Ok((N::int(i64::from(*b)), Look::Plain)),
            V::Fault(f) => Err(V::Fault(*f)),
            V::Text(t) => match number(t.trim()).or_else(|| dated(t.trim()).map(V::date)) { Some(V::Num(n, l)) => Ok((n, l)), _ => { let s = say!("{t} is a text, and a number is needed", t = Expr::str(format!("\"{t}\""))); Err(self.fault(Fault::Value, s)) } },
        }
    }
    fn two(&mut self, op: Op, x: V, y: V) -> V {
        if let V::Fault(_) = x { return x }
        if let V::Fault(_) = y { return y }
        if op == Op::Join { return V::Text(x.text() + &y.text()) }
        if matches!(op, Op::Eq | Op::Ne | Op::Lt | Op::Le | Op::Gt | Op::Ge) {
            let o = order(&x, &y);
            return V::Bool(match op { Op::Eq => o.is_eq(), Op::Ne => o.is_ne(), Op::Lt => o.is_lt(), Op::Le => o.is_le(), Op::Gt => o.is_gt(), _ => o.is_ge() });
        }
        let ((a, p), (b, q)) = match (self.num(&x), self.num(&y)) { (Ok(a), Ok(b)) => (a, b), (Err(f), _) | (_, Err(f)) => return f };
        use Look::*;
        let look = match (op, p, q) {
            (Op::Add, Date, Plain | Percent) | (Op::Add, Plain | Percent, Date) | (Op::Sub, Date, Plain | Percent) => Date,
            (Op::Add | Op::Sub, Time, Time | Plain) | (Op::Add, Plain, Time) => Time,
            (Op::Add | Op::Sub, Percent, Percent) => Percent,
            (Op::Add | Op::Sub, Money(a), Money(b)) if a == b => p,
            (Op::Add | Op::Sub, Money(_), Plain) | (Op::Mul | Op::Div, Money(_), Plain | Percent) => p,
            (Op::Add | Op::Sub, Plain, Money(_)) | (Op::Mul, Plain | Percent, Money(_)) => q,
            _ => Plain,
        };
        let r = match op {
            Op::Add => a.add(&b),
            Op::Sub => a.sub(&b),
            Op::Mul => a.mul(&b),
            Op::Div => match a.div(&b) { Some(n) => n, None => return self.fault(Fault::Div, say!("Something is divided by 0 or by an empty cell")) },
            _ => match a.pow(&b) { Some(n) => n, None => return self.fault(Fault::Number, say!("{a} to the power {b} is no number", a = V::n(a).expr(), b = V::n(b).expr())) },
        };
        if !r.f().is_finite() { return self.fault(Fault::Number, say!("The number is too large")) }
        V::Num(r, look)
    }
}
/// Numbers come before texts, and texts before truth values; an empty cell is 0 or an empty text, as the other one needs.
pub fn order(x: &V, y: &V) -> std::cmp::Ordering {
    let rank = |v: &V| match v { V::Num(..) => 0, V::Text(_) => 1, V::Bool(_) => 2, _ => 3 };
    match (x, y) {
        (V::Num(a, _), V::Num(b, _)) => a.cmp(b),
        (V::Text(a), V::Text(b)) => a.to_lowercase().cmp(&b.to_lowercase()),
        (V::Bool(a), V::Bool(b)) => a.cmp(b),
        (V::Empty, V::Empty) => std::cmp::Ordering::Equal,
        (V::Empty, y) => order(&like(y), y),
        (x, V::Empty) => order(x, &like(x)),
        _ => rank(x).cmp(&rank(y)),
    }
}
fn like(v: &V) -> V {
    match v { V::Text(_) => V::Text(String::new()), V::Bool(_) => V::Bool(false), _ => V::int(0) }
}
pub fn ring(r: &[Place]) -> String {
    r.iter().chain(r.first()).map(|p| name(p.0, p.1)).collect::<Vec<_>>().join(" \u{2192} ")
}
