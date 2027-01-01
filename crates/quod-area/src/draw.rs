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
//! | `{"image", {{x0, y0}, {x1, y1}}, "..."}` | a PNG file in Base64 between these corners; made by `pixels.rs` |
//!
//! A shape may end with a list of rules: `"id" -> "c"`, a name for it; `"say" -> "the side c, 5 cm long"`, what is said when
//! somebody taps on it or cannot see it; `"of" -> expression`, what it stands for. Rules that a door does not know are kept.
//!
//! Colours are names of [`COLOURS`], so that a picture can be drawn on any ground. The tints, blue, green, yellow and orange,
//! are for areas with words on them, such as the sea and the countries of a map. The shades are one colour from weak to strong,
//! for numbers that are shown by areas. Options: `"range" -> {{x0, x1}, {y0, y1}}`
//! (needed), `"axes" -> True`, `"stretch" -> True` (one unit need not be as long both ways), `"title" -> "..."`, and
//! `"say" -> "..."`, one sentence for somebody who does not see the picture. `"sound" -> "..."` is a WAV file in Base64: the
//! page puts a button beside the picture that plays it, and never plays it by itself.
//!
//! A handle is a place that a person can drag: `{{x, y}, way, f}`. The ways:
//!
//! | way | |
//! |---|---|
//! | `{"line", {{x0, y0}, {x1, y1}}, {lo, hi}}` | one number, from `lo` to `hi` along the line |
//! | `{"path", {{x, y}, ...}, {lo, hi}}` | one number along a curve, by its length |
//! | `{"plane", {{x0, x1}, {y0, y1}}}` | two numbers, the place itself |
//! | `{"slider", "a", {lo, hi}}` | one number, on a slider with this name beside the picture; it stands at `x` |
//!
//! `f` of these numbers is a list of rules that say what changes in the source and not how the new picture looks:
//! `Function[v, {"#" -> Triangle[3, 4, v]}]`. `"#"` is the thing that the picture is about, the first argument of the call
//! that drew it; any other name is one of the document. The program works out everything that follows, so a picture on a
//! page, a slider and a construction are one mechanism, and what a pull did can stand in a notebook.
//!
//! A handle may end with a list of rules, as a shape may: `"say" -> "the point A"`, what it is called when somebody points at
//! it or moves it with the keys, and `"step" -> 1/2`: its numbers are multiples of a half then, and the arrow keys go from one to
//! the next. On a closed path the last one is followed by the first, so the hand of a clock goes round.
//! A picture that several calls lead to names its own among the rules of `f`, `"call" -> Hold[CoinPicture[2, "EUR"]]`: the
//! other changes are then made in this one and not in the call that somebody asked with.
//! `"bare" -> True` says that the picture shows something in this place already, so that no ring is drawn over it.
use crate::Say;
use quod_expr::Expr;

pub const COLOURS: &[&str] = &["ink", "dim", "faint", "ground", "good", "bad", "series1", "series2", "series3", "series4", "series5", "series6", "series7", "series8", "tint1", "tint2", "tint3", "tint4", "shade1", "shade2", "shade3", "shade4"];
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
fn rules(e: &Expr) -> bool {
    e.is_list() && !e.is_empty() && e.args().iter().all(|r| r.args_of("Rule").is_some_and(|r| r[0].as_str().is_some()))
}
/// What a rule at the end of a shape says.
pub fn mark<'e>(shape: &'e Expr, name: &str) -> Option<&'e Expr> {
    let l = shape.args().last().filter(|l| rules(l))?;
    l.args().iter().find(|r| r.args()[0].as_str() == Some(name)).map(|r| &r.args()[1])
}
fn shape(e: &Expr) -> bool {
    let Some((kind, a)) = e.args().split_first().filter(|_| e.is_list()) else { return false };
    let a = match a.split_last() { Some((l, a)) if rules(l) => a, _ => a };
    match (kind.as_str(), a) {
        (Some("line"), [p, c, w]) => points(p).is_some() && colour(c) && size(w),
        (Some("area"), [p, c]) => points(p).is_some() && colour(c),
        (Some("circle"), [p, r, c, w]) => point(p).is_some() && size(r) && colour(c) && size(w),
        (Some("disc"), [p, r, c]) => point(p).is_some() && size(r) && colour(c),
        (Some("text"), [p, t, c, s]) => point(p).is_some() && t.as_str().is_some() && colour(c) && s.as_i64().is_some_and(|s| s.abs() < 2),
        (Some("image"), [p, d]) => points(p).is_some_and(|p| p.len() == 2 && p[0][0] < p[1][0] && p[0][1] < p[1][1]) && d.as_str().is_some_and(|d| d.starts_with("iVBORw0KGgo") && d.bytes().all(|c| c.is_ascii_alphanumeric() || matches!(c, b'+' | b'/' | b'='))),
        _ => false,
    }
}
fn option(e: &Expr) -> bool {
    let Some([k, v]) = e.args_of("Rule") else { return false };
    match k.as_str() {
        Some("range") => points(v).is_some_and(|v| v.len() == 2 && v.iter().all(|p| p[0] < p[1])),
        Some("axes" | "stretch") => v.is_sym("True") || v.is_sym("False"),
        Some("title" | "sound") => v.as_str().is_some(),
        Some("say") => Say::of(v).is_some(),
        _ => false,
    }
}
/// How a handle moves.
#[derive(Clone, Debug, PartialEq)]
pub enum Way {
    Line([P; 2], P),
    Path(Vec<P>, P),
    Plane([P; 2]),
    Slider(String, P),
}
impl Way {
    fn expr(&self, p: &Picture) -> Expr {
        let name = |n: &str, a: Vec<Expr>| Expr::list([Expr::str(n)].into_iter().chain(a).collect());
        let pair = |r: &P| Expr::list(r.map(Expr::real).to_vec());
        match self {
            Way::Line(l, r) => name("line", vec![p.path(l.iter().copied()), pair(r)]),
            Way::Path(l, r) => name("path", vec![p.path(l.iter().copied()), pair(r)]),
            Way::Slider(n, r) => name("slider", vec![Expr::str(n.as_str()), pair(r)]),
            Way::Plane(r) => name("plane", vec![Expr::list(r.iter().map(pair).collect())]),
        }
    }
    pub fn of(e: &Expr) -> Option<Way> {
        let up = |r: &P| r[0] < r[1];
        match (e.args().first()?.as_str()?, &e.args()[1..]) {
            ("line", [l, r]) => Some(Way::Line(points(l)?.try_into().ok()?, point(r).filter(up)?)),
            ("path", [l, r]) => Some(Way::Path(points(l).filter(|l| l.len() > 1)?, point(r).filter(up)?)),
            ("slider", [n, r]) => Some(Way::Slider(n.as_str().filter(|n| !n.is_empty())?.into(), point(r).filter(up)?)),
            ("plane", [r]) => Some(Way::Plane(points(r)?.try_into().ok().filter(|r: &[P; 2]| r.iter().all(up))?)),
            _ => None,
        }
    }
}
fn handle(e: &Expr) -> bool {
    let (at, way, f, more) = match e.args() { [at, way, f] => (at, way, f, None), [at, way, f, more] => (at, way, f, Some(more)), _ => return false };
    let letters = match Way::of(way) { None => return false, Some(Way::Plane(_)) => 2, _ => 1 };
    let known = |r: &Expr| match r.args()[0].as_str() {
        Some("say") => Say::of(&r.args()[1]).is_some(),
        Some("bare") => r.args()[1].is_sym("True"),
        Some("step") => step(e).is_some(),
        _ => false,
    };
    if more.is_some_and(|m| !rules(m) || !m.args().iter().all(known)) {
        return false;
    }
    let Some([x, body]) = f.args_of("Function") else { return false };
    point(at).is_some() && (if x.is_list() { x.len() } else { 1 }) == letters && rules(body)
}
/// The numbers of a handle are multiples of this fraction. In a picture that was read from text it is still a division.
pub fn step(handle: &Expr) -> Option<[i64; 2]> {
    let e = mark(handle, "step")?;
    let under = |e: &Expr| e.args_of("Power").filter(|a| a.len() == 2 && a[1].is_int(-1)).and_then(|a| a[0].as_i64());
    let one = match e.as_rat() {
        Some(r) => [r.num().to_i64()?, r.den().to_i64()?],
        None => match e.args_of("Times") { Some([p, q]) => [p.as_i64()?, under(q)?], _ => [1, under(e)?] },
    };
    one.iter().all(|x| (1..=1_000_000).contains(x)).then_some(one)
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
    pub(crate) fn with(mut self, shape: Expr) -> Picture {
        self.shapes.push(shape);
        self
    }
    /// The whole picture in one sentence, for somebody who does not see it.
    pub fn say(self, s: impl Into<Say>) -> Picture {
        self.option("say", s.into().expr())
    }
    /// The last shape has this name, and this is what there is to say about it.
    pub fn mark(mut self, id: &str, s: impl Into<Say>, of: Option<Expr>) -> Picture {
        if let Some(l) = self.shapes.pop() {
            let rule = |k: &str, v: Expr| Expr::call("Rule", vec![Expr::str(k), v]);
            let r = [rule("id", Expr::str(id)), rule("say", s.into().expr())].into_iter().chain(of.map(|e| rule("of", e))).collect();
            self.shapes.push(Expr::list(l.args().iter().cloned().chain([Expr::list(r)]).collect()));
        }
        self
    }
    /// A place to drag. `changes` are the new sources with `letters` in them: `[("#", Triangle[3, 4, v])]`.
    pub fn handle(mut self, at: P, way: Way, letters: &[&str], changes: &[(&str, Expr)]) -> Picture {
        let x: Vec<Expr> = letters.iter().map(|x| Expr::sym(x)).collect();
        let body = Expr::list(changes.iter().map(|(n, e)| Expr::call("Rule", vec![Expr::str(*n), e.clone()])).collect());
        let f = Expr::call("Function", vec![if x.len() == 1 { x[0].clone() } else { Expr::list(x) }, body]);
        self.handles.push(Expr::list(vec![self.pair(at), way.expr(&self), f]));
        self
    }
    /// What the last handle is called, and the grid that its numbers keep to, as a fraction: `Some([1, 2])` for halves.
    pub fn grip(self, s: impl Into<Say>, step: Option<[i64; 2]>) -> Picture {
        self.gripped(s.into(), step, false)
    }
    /// The same for a handle whose place has its own mark in the picture, such as a vertex with its name: no ring is drawn.
    pub fn bare(self, s: impl Into<Say>, step: Option<[i64; 2]>) -> Picture {
        self.gripped(s.into(), step, true)
    }
    fn gripped(mut self, s: Say, step: Option<[i64; 2]>, bare: bool) -> Picture {
        if let Some(l) = self.handles.pop() {
            let rule = |k: &str, v: Expr| Expr::call("Rule", vec![Expr::str(k), v]);
            let r = [rule("say", s.expr())].into_iter().chain(step.map(|s| rule("step", Expr::frac(s[0], s[1])))).chain(bare.then(|| rule("bare", Expr::bool(true)))).collect();
            self.handles.push(Expr::list(l.args().iter().cloned().chain([Expr::list(r)]).collect()));
        }
        self
    }
    /// A number that is changed beside the picture and not in it. `changes` as for a handle, with the letter `v`.
    pub fn slider(self, name: &str, value: f64, range: P, changes: &[(&str, Expr)]) -> Picture {
        self.handle([value, 0.0], Way::Slider(name.into(), range), &["v"], changes)
    }
    pub fn done(self) -> Expr {
        Expr::call("Drawing", vec![Expr::list(self.shapes), Expr::list(self.options), Expr::list(self.handles)])
    }
}
