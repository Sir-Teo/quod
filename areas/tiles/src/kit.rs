//! What all pictures share. A drawing is 100 units wide, so that a unit is 4 pixels, a digit about 2 units, and the place that
//! a finger can hit 11 units. Whatever is coloured is hatched or ringed as well, so nothing hangs on the colour.
use quod_area::draw::{Picture, Way};
use quod_area::Say;
use quod_expr::Expr;

pub type P = [f64; 2];
pub fn list(v: Vec<Expr>) -> Expr {
    Expr::list(v)
}
pub fn int(n: i64) -> Expr {
    Expr::from(n)
}
pub fn ints(v: &[i64]) -> Expr {
    list(v.iter().map(|x| int(*x)).collect())
}
pub fn call(h: &str, a: Vec<Expr>) -> Expr {
    Expr::call(h, a)
}
/// The letter of a handle.
pub fn v() -> Expr {
    Expr::sym("v")
}
pub fn plus(a: Expr, b: i64) -> Expr {
    call("Plus", vec![a, int(b)])
}
/// The whole numbers of a list, if it has as many as wanted.
pub fn whole<const N: usize>(e: &Expr) -> Option<[i64; N]> {
    let v = (0..e.len()).map(|k| e.at(k)?.as_i64()).collect::<Option<Vec<i64>>>()?;
    if e.is_list() { v.try_into().ok() } else { None }
}
pub fn many(n: i64, one: &str) -> String {
    if n == 1 { format!("1 {one}") } else { format!("{n} {one}s") }
}
/// a, b and c
pub fn joined(v: &[String]) -> String {
    match v { [] => String::new(), [a] => a.clone(), [a @ .., b] => format!("{} and {b}", a.join(", ")) }
}
pub trait Kit: Sized {
    fn frame(self, a: P, b: P, w: f64) -> Self;
    /// Filled and hatched.
    fn full(self, a: P, b: P, colour: &str) -> Self;
    fn hatch(self, a: P, b: P) -> Self;
    /// A slider that goes from one whole number to the next.
    fn dial(self, name: &'static str, at: i64, range: [i64; 2], changes: &[(&str, Expr)]) -> Self;
    fn pull(self, at: P, way: Way, say: &'static str, step: [i64; 2], changes: &[(&str, Expr)]) -> Self;
    fn name(self, id: &str, n: usize, s: impl Into<Say>) -> Self;
}
impl Kit for Picture {
    fn frame(self, a: P, b: P, w: f64) -> Picture {
        self.line([a, [b[0], a[1]], b, [a[0], b[1]], a], "ink", w)
    }
    fn hatch(self, a: P, b: P) -> Picture {
        let (wide, high) = (b[0] - a[0], b[1] - a[1]);
        let n = ((wide + high) / 3.0).ceil().max(2.0) as usize;
        (1..n).fold(self, |p, k| {
            // The line x + y = t inside of the box
            let t = (wide + high) * k as f64 / n as f64;
            let (x0, x1) = ((t - high).max(0.0), t.min(wide));
            p.line([[a[0] + x0, a[1] + t - x0], [a[0] + x1, a[1] + t - x1]], "dim", 1.0)
        })
    }
    fn full(self, a: P, b: P, colour: &str) -> Picture {
        self.area([a, [b[0], a[1]], b, [a[0], b[1]]], colour).hatch(a, b)
    }
    fn dial(self, name: &'static str, at: i64, range: [i64; 2], changes: &[(&str, Expr)]) -> Picture {
        if range[0] >= range[1] { return self }
        self.slider(name, at as f64, range.map(|x| x as f64), changes).grip(name, Some([1, 1]))
    }
    fn pull(self, at: P, way: Way, say: &'static str, step: [i64; 2], changes: &[(&str, Expr)]) -> Picture {
        let letters: &[&str] = if matches!(way, Way::Plane(_)) { &["x", "y"] } else { &["v"] };
        self.handle(at, way, letters, changes).grip(say, Some(step))
    }
    fn name(self, id: &str, n: usize, s: impl Into<Say>) -> Picture {
        self.mark(&format!("{id} {n}"), s, None)
    }
}
/// The call that a picture belongs to: people also ask for it with words that lead to another call.
pub fn own_call(e: Expr) -> (&'static str, Expr) {
    ("call", call("Hold", vec![e]))
}
pub fn option(name: &str, v: &Expr) -> Expr {
    call("Rule", vec![Expr::sym(name), v.clone()])
}
