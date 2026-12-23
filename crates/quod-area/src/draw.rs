//! Pictures. A picture is a value of three plain lists, and only the doors turn it into something for a screen:
//!
//! `Drawing[{shapes}, {options}, {handles}]`
//!
//! | shape | |
//! |---|---|
//! | `{"line", {{x, y}, ...}, colour, width}` | through these points |
//! | `{"area", {{x, y}, ...}, colour}` | filled |
//! | `{"circle", {x, y}, r, colour, width}` | |
//! | `{"disc", {x, y}, r, colour}` | |
//! | `{"text", {x, y}, "text", colour, side}` | side -1: ends there, 0: in the middle, 1: begins there |
//!
//! Colours are names of [`COLOURS`], so that a picture can be drawn on any ground. Options: `"range" -> {{x0, x1}, {y0, y1}}`
//! (needed), `"axes" -> True`, `"stretch" -> True` (one unit need not be as long both ways), `"title" -> "..."`.
//!
//! A handle is a place that a person can drag: `{{x, y}, {{x0, y0}, {x1, y1}}, {lo, hi}, f}`. It moves on the line between
//! the two points, which stand for `lo` and `hi`; at `v` the program evaluates `f[v]` and shows that instead. `f` is an
//! expression like every other, so moving a handle is a call that can stand in a notebook.
use quod_expr::Expr;

pub const COLOURS: &[&str] = &["ink", "dim", "faint", "ground", "good", "bad", "series1", "series2", "series3", "series4", "series5", "series6", "series7", "series8"];
type P = [f64; 2];

pub fn num(e: &Expr) -> Option<f64> {
    e.as_real().or_else(|| e.as_rat().map(|r| r.to_f64())).filter(|x| x.is_finite())
}
pub fn point(e: &Expr) -> Option<P> {
    if e.len() != 2 || !e.is_list() { None } else { Some([num(&e.at(0)?)?, num(&e.at(1)?)?]) }
}
pub fn points(e: &Expr) -> Option<Vec<P>> {
    if e.is_list() { (0..e.len()).map(|k| point(&e.at(k)?)).collect() } else { None }
}
fn colour(e: &Expr) -> bool {
    e.as_str().is_some_and(|c| COLOURS.contains(&c))
}
fn size(e: &Expr) -> bool {
    num(e).is_some_and(|x| x >= 0.0)
}
fn shape(e: &Expr) -> bool {
    let Some((kind, a)) = e.args().split_first().filter(|_| e.is_list()) else { return false };
    match (kind.as_str(), a) {
        (Some("line"), [p, c, w]) => points(p).is_some() && colour(c) && size(w),
        (Some("area"), [p, c]) => points(p).is_some() && colour(c),
        (Some("circle"), [p, r, c, w]) => point(p).is_some() && size(r) && colour(c) && size(w),
        (Some("disc"), [p, r, c]) => point(p).is_some() && size(r) && colour(c),
        (Some("text"), [p, t, c, s]) => point(p).is_some() && t.as_str().is_some() && colour(c) && s.as_i64().is_some_and(|s| s.abs() < 2),
        _ => false,
    }
}
fn option(e: &Expr) -> bool {
    let Some([k, v]) = e.args_of("Rule") else { return false };
    match k.as_str() {
        Some("range") => points(v).is_some_and(|v| v.len() == 2 && v.iter().all(|p| p[0] < p[1])),
        Some("axes" | "stretch") => v.is_sym("True") || v.is_sym("False"),
        Some("title") => v.as_str().is_some(),
        _ => false,
    }
}
fn handle(e: &Expr) -> bool {
    let [at, way, range, f] = e.args() else { return false };
    point(at).is_some() && points(way).is_some_and(|w| w.len() == 2) && point(range).is_some_and(|r| r[0] < r[1]) && f.head_name() == Some("Function")
}
/// Nothing else is a picture: no text with code in it, no colour or shape that a door does not know.
pub fn is(e: &Expr) -> bool {
    let Some([s, o, h]) = e.args_of("Drawing") else { return false };
    s.is_list() && o.is_list() && h.is_list() && s.args().iter().all(shape) && o.args().iter().all(option) && o.args().iter().any(|o| o.args()[0].as_str() == Some("range")) && h.args().iter().all(handle)
}
pub fn setting<'e>(e: &'e Expr, name: &str) -> Option<&'e Expr> {
    e.args().get(1)?.args().iter().find(|o| o.args()[0].as_str() == Some(name)).map(|o| &o.args()[1])
}
/// Makes one: `Picture::new([0., 9.], [0., 9.]).line([[0., 0.], [9., 9.]], "ink", 1.).done()`. y grows upwards.
pub struct Picture {
    shapes: Vec<Expr>,
    options: Vec<Expr>,
    handles: Vec<Expr>,
    /// A place is kept to a millionth of the picture, so that it is the same on every machine.
    fine: P,
}
impl Picture {
    pub fn new(x: P, y: P) -> Picture {
        let fine = [x, y].map(|r| 10f64.powi(6 - (r[1] - r[0]).abs().max(1e-300).log10().floor() as i32));
        let ends = [x, y].map(|r| Expr::list(r.map(Expr::real).to_vec()));
        Picture { shapes: vec![], options: vec![], handles: vec![], fine }.option("range", Expr::list(ends.to_vec()))
    }
    fn pair(&self, p: P) -> Expr {
        Expr::list([0, 1].map(|k| Expr::real((p[k] * self.fine[k]).round() / self.fine[k] + 0.0)).to_vec())
    }
    fn path(&self, p: impl IntoIterator<Item = P>) -> Expr {
        Expr::list(p.into_iter().map(|p| self.pair(p)).collect())
    }
    pub fn option(mut self, name: &str, v: Expr) -> Picture {
        self.options.push(Expr::call("Rule", vec![Expr::str(name), v]));
        self
    }
    fn shape(mut self, kind: &str, a: impl IntoIterator<Item = Expr>) -> Picture {
        self.shapes.push(Expr::list([Expr::str(kind)].into_iter().chain(a).collect()));
        self
    }
    pub fn line(self, p: impl IntoIterator<Item = P>, colour: &str, width: f64) -> Picture {
        let p = self.path(p);
        self.shape("line", [p, Expr::str(colour), Expr::real(width)])
    }
    pub fn area(self, p: impl IntoIterator<Item = P>, colour: &str) -> Picture {
        let p = self.path(p);
        self.shape("area", [p, Expr::str(colour)])
    }
    pub fn circle(self, at: P, r: f64, colour: &str, width: f64) -> Picture {
        let p = self.pair(at);
        self.shape("circle", [p, Expr::real(r), Expr::str(colour), Expr::real(width)])
    }
    pub fn disc(self, at: P, r: f64, colour: &str) -> Picture {
        let p = self.pair(at);
        self.shape("disc", [p, Expr::real(r), Expr::str(colour)])
    }
    pub fn text(self, at: P, text: impl Into<String>, colour: &str, side: i64) -> Picture {
        let p = self.pair(at);
        self.shape("text", [p, Expr::str(text), Expr::str(colour), Expr::from(side)])
    }
    /// `at` moves between `from`, where `name` is `range[0]`, and `to`. `body` is what to show, with `name` in it.
    pub fn handle(mut self, at: P, [from, to]: [P; 2], range: P, name: &str, body: Expr) -> Picture {
        let (at, way) = (self.pair(at), self.path([from, to]));
        self.handles.push(Expr::list(vec![at, way, Expr::list(range.map(Expr::real).to_vec()), Expr::call("Function", vec![Expr::sym(name), body])]));
        self
    }
    pub fn done(self) -> Expr {
        Expr::call("Drawing", vec![Expr::list(self.shapes), Expr::list(self.options), Expr::list(self.handles)])
    }
}
