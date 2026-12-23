//! Writes the scenes shown by `web/demo-graphics.html`:
//! `cargo run -p quod-graphics --example demo > web/demo-graphics.json`
use quod_graphics::{draw, Request};

const SHOW: &[(&str, &str)] = &[
    ("Poles are poles", "Plot[Tan[x], {x, -5, 5}]"),
    ("Faster than any screen", "Plot[Sin[1/x], {x, -1/2, 1/2}]"),
    ("A spike no sampling would find", "Plot[1/(1 + 10^8 (x - 3/10)^2), {x, 0, 1}]"),
    ("Crossings and turning points", "Plot[{Sin[x], Cos[x], Sin[x] + Cos[x]}, {x, 0, 2 Pi}]"),
    ("It picks the interesting part", "Plot[(2 x + 1)/(x - 1), x]"),
    ("Move the sliders", "Manipulate[Plot[a Sin[b x], {x, 0, 10}, PlotRange -> {-3, 3}], {a, 1, 3, 1/2}, {b, 1, 3, 1/4}]"),
    ("Every loop of an implicit curve", "ContourPlot[{y^2 == x^3 + x^2, x^2 + y^2 == 1}, {x, -2, 2}, {y, -2, 2}]"),
    ("Contours", "ContourPlot[Sin[x] + Cos[y], {x, -5, 5}, {y, -5, 5}]"),
    ("Regions", "RegionPlot[x^2 + y^2 < 4 && y >= x^2 - 1, {x, -3, 3}, {y, -3, 3}]"),
    ("The flow of a pendulum", "StreamPlot[{y, -Sin[x]}, {x, -6, 6}, {y, -4, 4}]"),
    ("Polar curves", "PolarPlot[Sin[5 t/2], {t, 0, 4 Pi}]"),
    ("Data", "BarChart[{{3, 5}, {4, 2}, {6, 7}}, ChartLabels -> {\"Mon\", \"Tue\", \"Wed\"}, ChartLegends -> {\"Before\", \"After\"}]"),
    ("Hills and valleys", "Plot3D[Sin[x] Cos[y], {x, -4, 4}, {y, -4, 4}]"),
    ("Surfaces that cross", "Plot3D[{x^2 - y^2, x + y}, {x, -2, 2}, {y, -2, 2}]"),
    ("Implicit surfaces", "ContourPlot3D[x^4 + y^4 + z^4 - (x^2 + y^2 + z^2) == -2/5, {x, -3/2, 3/2}, {y, -3/2, 3/2}, {z, -3/2, 3/2}]"),
    ("Volumes of revolution", "RevolutionPlot3D[Sqrt[x], {x, 0, 4}, RevolutionAxis -> \"X\", Capped -> True]"),
    ("Curves in space", "ParametricPlot3D[{Cos[t], Sin[t], t/5}, {t, 0, 20}]"),
];

fn main() {
    let mut out = vec![];
    for (head, src) in SHOW {
        let e = quod_expr::parse(src).expect("demo input parses");
        let req = |params| Request { width: 640.0, height: 400.0, params, ..Request::default() };
        let s = draw(&e, &req(vec![])).unwrap_or_else(|m| panic!("{src}: {m}"));
        let mut j = format!("{{\"head\":\"{head}\",\"source\":\"{}\",\"scene\":{}", src.replace('"', "\\\""), s.json());
        if src.starts_with("Manipulate") {
            // there is no engine behind the demo page, so every slider position is drawn ahead
            j.push_str(",\"frames\":{");
            let mut f = vec![];
            for a in 0..=4 { for b in 0..=8 {
                let (a, b) = (1.0 + a as f64 / 2.0, 1.0 + b as f64 / 4.0);
                f.push(format!("\"{a},{b}\":{}", draw(&e, &req(vec![("a".into(), a), ("b".into(), b)])).unwrap().json()));
            } }
            j.push_str(&f.join(","));
            j.push('}');
        }
        j.push('}');
        eprintln!("{:>7} kB  {src}", j.len() / 1024);
        out.push(j);
    }
    println!("[{}]", out.join(",\n"));
}
