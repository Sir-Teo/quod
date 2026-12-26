//! Plots: what `plot` and its helpers collect becomes a chart of Quod.
use crate::value::*;
use quod_expr::Expr;

struct Curve {
    x: Vec<f64>,
    y: Vec<f64>,
    colour: Option<&'static str>,
    dash: Option<&'static str>,
    dots: bool,
    line: bool,
}
#[derive(Default)]
struct Axes {
    curves: Vec<Curve>,
    /// A ready chart: bars, a histogram.
    whole: Option<(&'static str, Vec<Expr>)>,
    title: String,
    labels: [String; 2],
    names: Vec<String>,
    lim: [Option<(f64, f64)>; 2],
    log: [bool; 2],
    grid: bool,
    equal: bool,
}
#[derive(Default)]
pub struct Figure {
    axes: Vec<Axes>,
    hold: bool,
}
fn sym(n: &str) -> Expr { Expr::sym(n) }
fn rule(n: &str, v: Expr) -> Expr { Expr::call("Rule", vec![sym(n), v]) }
/// `'r--o'`: colour, line and points.
fn style(t: &str) -> Option<(Option<&'static str>, Option<&'static str>, bool, bool)> {
    let (mut colour, mut dash, mut dots, mut line) = (None, None, false, false);
    let mut t = t.trim();
    while let Some(c) = t.chars().next() {
        let mut n = c.len_utf8();
        if t.starts_with("--") { dash = Some("Dashed"); line = true; n = 2 } else if t.starts_with("-.") { dash = Some("DotDashed"); line = true; n = 2 } else {
            match c {
                '-' => line = true,
                ':' => { dash = Some("Dotted"); line = true }
                'r' => colour = Some("Red"), 'g' => colour = Some("Green"), 'b' => colour = Some("Blue"), 'k' => colour = Some("Black"), 'm' => colour = Some("Magenta"), 'c' => colour = Some("Cyan"), 'y' => colour = Some("Yellow"), 'w' => colour = Some("White"),
                'o' | '.' | '*' | '+' | 'x' | 's' | 'd' | '^' | 'v' | '<' | '>' | 'p' | 'h' => dots = true,
                _ => return None,
            }
        }
        t = &t[n..];
    }
    // Points alone have no line
    Some((colour, dash, dots, line || !dots))
}
impl Figure {
    fn now(&mut self) -> &mut Axes { if self.axes.is_empty() { self.axes.push(Axes::default()) } let n = self.axes.len() - 1; &mut self.axes[n] }
    pub fn hold(&mut self, on: Option<bool>) { self.hold = on.unwrap_or(!self.hold) }
    /// A new pair of axes beside or below.
    pub fn next(&mut self) { if self.axes.last().is_none_or(|a| !a.curves.is_empty() || a.whole.is_some()) { self.axes.push(Axes::default()) } self.hold = false }
    /// `plot` begins again unless `hold on` was said.
    fn fresh(&mut self) { if !self.hold { let grid = false; *self.now() = Axes { grid, ..Axes::default() } } }
    pub fn plot(&mut self, a: &[V], log: [bool; 2], points: bool) -> W<()> {
        let mut k = 0;
        let mut new = vec![];
        while k < a.len() {
            if a[k].is_text() { let n = a[k].string()?; if !["linewidth", "markersize"].contains(&n.to_lowercase().as_str()) { return no(format!("The option {n} of a plot is not here yet")) } k += 2; continue }
            let first = a[k].arr()?;
            let (x, y) = match a.get(k + 1) { Some(V::Arr(y)) if y.class != Class::Char => { k += 2; (Some(first), y) } _ => { k += 1; (None, first) } };
            // Size and colour of the points of a scatter plot are passed over with their number
            let mut look = (None, None, points, !points);
            while let Some(t) = a.get(k).filter(|t| t.is_text()) {
                let s = t.string()?;
                if s.eq_ignore_ascii_case("filled") { k += 1; continue }
                let Some(l) = style(&s) else { break };
                look = if points { (l.0, None, true, false) } else { l };
                k += 1;
            }
            let columns = |a: &Arr| if a.is_vector() { vec![a.v.clone()] } else { (0..a.cols()).map(|j| a.v[j * a.rows()..(j + 1) * a.rows()].to_vec()).collect() };
            let ys = match x { Some(x) if x.is_vector() && !y.is_vector() && x.v.len() != y.rows() && x.v.len() == y.cols() => columns(&y.turned()), _ => columns(y) };
            let xs = x.map(columns);
            for (j, y) in ys.into_iter().enumerate() {
                let x = match &xs { Some(x) => x.get(if x.len() == 1 { 0 } else { j }).cloned().unwrap_or_default(), None => (1..=y.len()).map(|k| k as f64).collect() };
                if x.len() != y.len() { return no(format!("There are {} values for x and {} for y", x.len(), y.len())) }
                new.push(Curve { x, y, colour: look.0, dash: look.1, dots: look.2, line: look.3 });
            }
        }
        if new.is_empty() { return no("A plot needs values") }
        self.fresh();
        let a = self.now();
        a.log = log;
        a.curves.extend(new);
        Ok(())
    }
    pub fn whole(&mut self, head: &'static str, args: Vec<Expr>) -> W<()> {
        if self.hold && self.axes.last().is_some_and(|a| !a.curves.is_empty() || a.whole.is_some()) { return no("Bars and curves in one picture are not here yet. Leave out hold on") }
        self.fresh();
        self.now().whole = Some((head, args));
        Ok(())
    }
    pub fn title(&mut self, t: String) { self.now().title = t }
    pub fn label(&mut self, k: usize, t: String) { self.now().labels[k] = t }
    pub fn names(&mut self, v: Vec<String>) { self.now().names = v }
    pub fn lim(&mut self, k: usize, l: (f64, f64)) { self.now().lim[k] = Some(l) }
    pub fn grid(&mut self, on: bool) { self.now().grid = on }
    pub fn equal(&mut self) { self.now().equal = true }
    pub fn clear(&mut self) { *self = Figure::default() }
    pub fn charts(self) -> Vec<Expr> { self.axes.into_iter().filter(|a| !a.curves.is_empty() || a.whole.is_some()).map(Axes::chart).collect() }
}
impl Axes {
    fn chart(self) -> Expr {
        let mut o = vec![];
        if !self.title.is_empty() { o.push(rule("PlotLabel", Expr::str(&self.title))) }
        if self.labels.iter().any(|l| !l.is_empty()) { o.push(rule("AxesLabel", Expr::list(self.labels.iter().map(|l| Expr::str(l)).collect()))) }
        if let Some((h, mut a)) = self.whole { a.extend(o); return Expr::call(h, a) }
        let range = |l: Option<(f64, f64)>| l.map_or(sym("All"), |l| Expr::list(vec![Expr::real(l.0), Expr::real(l.1)]));
        if self.lim.iter().any(Option::is_some) { o.push(rule("PlotRange", Expr::list(self.lim.iter().map(|l| range(*l)).collect()))) }
        if self.grid { o.push(rule("GridLines", sym("Automatic"))) }
        if self.equal { o.push(rule("AspectRatio", sym("Automatic"))) }
        if !self.names.is_empty() { o.push(rule("PlotLegends", Expr::list(self.names.iter().map(|l| Expr::str(l)).collect()))) }
        let lines = self.curves.iter().all(|c| c.line);
        let points = self.curves.iter().all(|c| !c.line);
        if self.curves.iter().any(|c| c.colour.is_some() || c.dash.is_some()) {
            // Without a colour of its own a curve has that of its number
            const COLOURS: [&str; 8] = ["Blue", "Orange", "Cyan", "Yellow", "Magenta", "Green", "Purple", "Red"];
            let look = |(k, c): (usize, &Curve)| { let p = sym(c.colour.unwrap_or(COLOURS[k % 8])); match c.dash { Some(d) => Expr::call("Directive", vec![p, sym(d)]), None => p } };
            o.push(rule("PlotStyle", Expr::list(self.curves.iter().enumerate().map(look).collect())));
        }
        if !lines && !points { o.push(rule("Joined", Expr::list(self.curves.iter().map(|c| sym(if c.line { "True" } else { "False" })).collect()))) }
        if lines && self.curves.iter().any(|c| c.dots) { o.push(rule("PlotMarkers", sym("Automatic"))) }
        let head = match (self.log, lines) { ([false, false], true) => "ListLinePlot", ([false, false], false) => "ListPlot", ([false, true], _) => "ListLogPlot", ([true, false], _) => "ListLogLinearPlot", _ => "ListLogLogPlot" };
        if self.log != [false, false] && lines { o.push(rule("Joined", sym("True"))) }
        // NaN has no place, and the line goes on across it
        let curve = |c: &Curve| Expr::list(c.x.iter().zip(&c.y).filter(|(x, y)| x.is_finite() && y.is_finite()).map(|(x, y)| Expr::list(vec![Expr::real(*x), Expr::real(*y)])).collect());
        let data = if let [c] = &self.curves[..] { curve(c) } else { Expr::list(self.curves.iter().map(curve).collect()) };
        Expr::call(head, [data].into_iter().chain(o).collect())
    }
}
