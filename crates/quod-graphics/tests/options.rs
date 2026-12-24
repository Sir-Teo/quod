//! Every option is used or refused by its name. None is left out in silence.
use quod_graphics::scene::{Item, Scene2};
use quod_graphics::{draw, known, Request, Scene, View};
fn of(src: &str) -> Result<Scene, String> {
    draw(&quod_expr::parse(src).unwrap(), &Request::default())
}
fn flat(src: &str) -> Scene2 {
    match of(src).unwrap_or_else(|e| panic!("{src}: {e}")).view { View::Flat(f) => f, _ => panic!("{src} is solid") }
}
/// One picture of every kind, and what stands in the place of its options.
const ALL: &[(&str, &str)] = &[
    ("Plot", "Plot[{Sin[x], Cos[x]}, {x, 0, 6}, #]"), ("LogPlot", "LogPlot[Exp[x], {x, 0, 6}, #]"), ("ParametricPlot", "ParametricPlot[{Cos[t], Sin[t]}, {t, 0, 6}, #]"), ("PolarPlot", "PolarPlot[1 + Cos[t], {t, 0, 6}, #]"),
    ("ContourPlot", "ContourPlot[x^2 + y^2, {x, -2, 2}, {y, -2, 2}, #]"), ("DensityPlot", "DensityPlot[x y, {x, -2, 2}, {y, -2, 2}, #]"), ("RegionPlot", "RegionPlot[x + y < 1, {x, 0, 2}, {y, 0, 2}, #]"),
    ("ListPlot", "ListPlot[{1, 4, 9}, #]"), ("ListLinePlot", "ListLinePlot[{{1, 4, 9}, {3, 2, 1}}, #]"), ("DiscretePlot", "DiscretePlot[n^2, {n, 1, 5}, #]"), ("BarChart", "BarChart[{3, 5, 2}, #]"), ("PieChart", "PieChart[{3, 5, 2}, #]"),
    ("Histogram", "Histogram[{1, 2, 2, 3, 3, 3}, #]"), ("BoxWhiskerChart", "BoxWhiskerChart[{{1, 2, 5}, {2, 3, 4}}, #]"), ("ArrayPlot", "ArrayPlot[{{1, 0}, {0, 2}}, #]"), ("Graphics", "Graphics[{Disk[]}, #]"),
    ("Plot3D", "Plot3D[x y, {x, 0, 1}, {y, 0, 1}, #]"), ("RingChart", "RingChart[{3, 5}, #]"), ("BubbleChart", "BubbleChart[{{{1, 2, 3}, {2, 1, 5}}, {{2, 2, 2}}}, #]"), ("DateListPlot", "DateListPlot[{{1, 4, 9}, {3, 2, 1}}, {2024, 1, 1}, #]"),
];
/// A value that says something else than the picture has anyway.
fn value(option: &str) -> &'static str {
    match option {
        "PlotLabel" | "ChartLabel" => "\"title\"",
        "AxesLabel" | "FrameLabel" | "PlotLegends" | "ChartLegends" | "ChartLabels" => "{\"p\", \"q\"}",
        "PlotRange" => "{-1, 1/2}",
        "AspectRatio" => "2",
        "ImageSize" => "200",
        "Axes" => "{False, True}",
        "AxesOrigin" => "{1, 1}",
        "AxesStyle" | "FrameStyle" | "GridLinesStyle" => "Dashed",
        "Frame" => "True",
        "Ticks" | "FrameTicks" | "GridLines" => "{{1}, {1}}",
        "Background" => "LightYellow",
        "LabelStyle" | "BaseStyle" => "Bold",
        "Epilog" | "Prolog" => "Point[{1, 1}]",
        "PlotTheme" => "\"Detailed\"",
        "PlotStyle" | "ChartStyle" | "ContourStyle" | "FillingStyle" => "Purple",
        "ScalingFunctions" => "\"Log\"",
        "Filling" => "Axis",
        "Joined" => "True",
        "PlotMarkers" | "ContourShading" => "None",
        "Mesh" => "None",
        "DataRange" => "{0, 10}",
        "Contours" => "3",
        "ColorFunction" => "GrayLevel",
        "ColorRules" => "{0 -> White}",
        "BarOrigin" => "Left",
        "ChartLayout" => "\"Percentile\"",
        "LabelingFunction" => "Above",
        "PlotPoints" => "9",
        "BoxRatios" => "{1, 1, 2}",
        o => panic!("no value to try for {o}"),
    }
}
#[test]
fn every_option_that_is_named_changes_the_picture() {
    let mut wrong = vec![];
    for (h, call) in ALL {
        let plain = of(&call.replace(", #", "")).unwrap_or_else(|e| panic!("{call}: {e}")).json();
        for o in known(h) {
            let v = match (*h, o) { ("LogPlot", "PlotRange") => "{1, 50}", ("LogPlot", "ScalingFunctions") => "None", ("DiscretePlot", "Filling") => "None", ("Plot3D", "Axes") => "False", _ => value(o) };
            let src = call.replace('#', &format!("{o} -> {v}"));
            match (*h, o) {
                // These always join their points, and have a sentence for whoever wants to change it
                ("Plot" | "LogPlot", "Joined") => continue,
                // What the bars and the legend are called shows where there are two of them
                (_, "FillingStyle") => { let src = src.replace("FillingStyle", "Filling -> Axis, FillingStyle"); assert_ne!(of(&src).unwrap().json(), of(&call.replace('#', "Filling -> Axis")).unwrap().json(), "{src}"); continue }
                ("BarChart", "ChartLegends") | ("DensityPlot" | "ContourPlot" | "ArrayPlot", "PlotLegends") => continue,
                _ => {}
            }
            match of(&src) {
                Err(e) => wrong.push(format!("{src}: {e}")),
                Ok(s) if s.json() == plain => wrong.push(format!("{src} looks as if nothing had been asked")),
                _ => {}
            }
        }
    }
    assert!(wrong.is_empty(), "{}", wrong.join("\n"));
}
#[test]
fn what_is_not_supported_is_refused_by_its_name() {
    for (h, call) in ALL {
        for o in ["RegionFunction -> f", "PlotStlye -> Red", "Colour -> Red", "ViewPoint -> Above", "\"Nonsense\" -> 1"] {
            let e = of(&call.replace('#', o)).err().unwrap_or_else(|| panic!("{h} took {o}"));
            assert!(e.contains(o.split(" ->").next().unwrap().trim_matches('"')), "{h}, {o}: {e}");
        }
        for o in ["ImageSize -> Enormous", "PlotLabel", "Background -> 7"] {
            assert!(h.contains("3D") || of(&call.replace('#', o)).is_err(), "{h} took {o}");
        }
        // How hard to try is no question of looks, and is answered with a note
        if !known(h).contains(&"PlotPoints") { assert!(of(&call.replace('#', "PlotPoints -> 7")).unwrap().notes.iter().any(|n| n.contains("PlotPoints")), "{h}") }
    }
    for (src, want) in [("PieChart[{3, -1}]", "negative"), ("PieChart[{0, 0}]", "0"), ("BarChart[{3, 1}, ChartStyle -> Dashed]", "colours"), ("Plot[x, {x, 0, 1}, PlotRange -> {3, 1}]", "smaller"), ("Plot[x, {x, 0, 1}, plotstyle -> Red]", "PlotStyle?"), ("Graphics[{Arrowheads[0.1], Arrow[{{0, 0}, {1, 1}}]}]", "Arrowheads"), ("BarChart[{{1, -2}}, ChartLayout -> \"Stacked\"]", "negative"), ("Plot[x, {x, 0, 1}, PlotLegends -> Placed[{\"a\"}, Right]]", "above")] {
        let e = of(src).err().unwrap_or_else(|| panic!("{src} was drawn"));
        assert!(e.contains(want), "{src}: {e}");
    }
}
#[test]
fn parts_and_stacks_add_up() {
    let f = flat("PieChart[{900, 400, 300}, ChartLabels -> {\"rent\", \"food\", \"rest\"}]");
    let Item::Pie { parts, .. } = &f.items[0] else { panic!() };
    assert_eq!(parts.iter().map(|p| p.text.as_str()).collect::<Vec<_>>(), ["900 (56.3 %)", "400 (25 %)", "300 (18.8 %)"]);
    assert!((parts.iter().map(|p| p.share).sum::<f64>() - 1.0).abs() < 1e-12);
    // Two parts that touch never have the same colour, whatever their number
    for n in 2..=24 {
        let f = flat(&format!("PieChart[Table[1, {{k, {n}}}]]"));
        let Item::Pie { parts, .. } = &f.items[0] else { panic!() };
        assert!((0..n).all(|k| parts[k].series != parts[(k + 1) % n].series), "{n}");
    }
    let f = flat("BarChart[{{3, 5, 2}, {4, 1, 2}}, ChartLayout -> \"Percentile\"]");
    let Item::Bars { bars, .. } = &f.items[0] else { panic!() };
    assert_eq!(bars[2].0[3], 100.0);
    assert!((bars[1].0[2] - 30.0).abs() < 1e-9 && (bars[1].0[3] - 80.0).abs() < 1e-9);
}
