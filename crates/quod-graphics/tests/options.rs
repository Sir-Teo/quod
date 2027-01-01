//! Every option is used or refused by its name. None is left out in silence.
use quod_graphics::scene::{Item, Scene2};
use quod_graphics::{draw, known, Request, Scene, View};
fn of(src: &str) -> Result<Scene, String> {
    draw(&quod_expr::parse(src).unwrap(), &Request::default())
}
fn flat(src: &str) -> Scene2 {
    match of(src).unwrap_or_else(|e| panic!("{src}: {e}")).view { View::Flat(f) => f, _ => panic!("{src} is solid") }
}
/// Everything about a picture but the words that asked for it.
fn looks(src: &str) -> Result<String, String> {
    of(src).map(|mut s| { s.source = String::new(); s.json() })
}
/// One picture of every kind, and what stands in the place of its options.
const ALL: &[(&str, &str)] = &[
    ("Plot", "Plot[{Sin[x], Cos[x]}, {x, 0, 6}, #]"), ("LogPlot", "LogPlot[Exp[x], {x, 0, 6}, #]"), ("ParametricPlot", "ParametricPlot[{Cos[t], Sin[t]}, {t, 0, 6}, #]"), ("PolarPlot", "PolarPlot[1 + Cos[t], {t, 0, 6}, #]"),
    ("ContourPlot", "ContourPlot[x^2 + y^2, {x, -2, 2}, {y, -2, 2}, #]"), ("DensityPlot", "DensityPlot[x y, {x, -2, 2}, {y, -2, 2}, #]"), ("RegionPlot", "RegionPlot[x + y < 1, {x, 0, 2}, {y, 0, 2}, #]"),
    ("ListPlot", "ListPlot[{1, 4, 9}, #]"), ("ListLinePlot", "ListLinePlot[{{1, 4, 9}, {3, 2, 1}}, #]"), ("DiscretePlot", "DiscretePlot[n^2, {n, 1, 5}, #]"), ("BarChart", "BarChart[{3, 5, 2}, #]"), ("PieChart", "PieChart[{3, 5, 2}, #]"),
    ("Histogram", "Histogram[{{1, 2, 2, 3, 3, 3}, {2, 4}}, #]"), ("BoxWhiskerChart", "BoxWhiskerChart[{{1, 2, 5}, {2, 3, 4}}, #]"), ("ArrayPlot", "ArrayPlot[{{1, 0}, {0, 2}}, #]"), ("Graphics", "Graphics[{Disk[]}, #]"),
    ("Plot3D", "Plot3D[x y, {x, 0, 2}, {y, 0, 1}, #]"), ("RingChart", "RingChart[{3, 5}, #]"), ("BubbleChart", "BubbleChart[{{{1, 2, 3}, {2, 1, 5}}, {{2, 2, 2}}}, #]"), ("DateListPlot", "DateListPlot[{{1, 4, 9}, {3, 2, 1}}, {2024, 1, 1}, #]"),
    ("StreamPlot", "StreamPlot[{y, -x}, {x, -2, 2}, {y, -2, 2}, #]"), ("VectorPlot", "VectorPlot[{y, -x}, {x, -2, 2}, {y, -2, 2}, #]"), ("SmoothHistogram", "SmoothHistogram[{{1, 2, 2, 3, 5}, {3, 4, 4, 6}}, #]"),
    ("StackedListPlot", "StackedListPlot[{{1, 2, 3}, {2, 2, 1}}, #]"), ("RadialAxisPlot", "RadialAxisPlot[{{4, 2, 5}, {1, 3, 2}}, #]"), ("PairedBarChart", "PairedBarChart[{1, 2}, {3, 4}, #]"), ("SectorChart", "SectorChart[{{1, 2}, {2, 1}}, #]"),
    ("SankeyDiagram", "SankeyDiagram[{{\"gas\", \"heat\", 3}, {\"gas\", \"loss\", 1}}, #]"), ("WordCloud", "WordCloud[{\"rain\", \"sun\", \"rain\"}, #]"), ("AngularGauge", "AngularGauge[35, {0, 50}, #]"),
    ("NumberLinePlot", "NumberLinePlot[{1, 2, 5}, #]"), ("TimelinePlot", "TimelinePlot[{{1969, 7, 20} -> \"moon\", {1957, 10, 4} -> \"satellite\"}, #]"), ("Spectrogram", "Spectrogram[Table[Sin[k], {k, 256}], #]"),
    ("ListPlot3D", "ListPlot3D[{{1, 2, 1}, {2, 5, 2}, {1, 2, 0}}, #]"), ("ListContourPlot", "ListContourPlot[{{1, 2, 1}, {2, 5, 2}, {1, 2, 0}}, #]"), ("ListDensityPlot", "ListDensityPlot[{{1, 2, 1}, {2, 5, 2}, {1, 2, 0}}, #]"), ("Graphics3D", "Graphics3D[{Sphere[]}, #]"),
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
        "PlotLabels" => "{\"first\"}",
        "InterpolationOrder" => "0",
        "ColorFunctionScaling" => "False",
        "Exclusions" => "None",
        "ContourLabels" | "PolarAxes" => "True",
        "RegionFunction" => "Function[{x, y}, x < 1/2]",
        "VectorPoints" | "StreamPoints" => "7",
        "SectorOrigin" => "{Pi/2, \"Counterclockwise\"}",
        "SampleRate" => "1000",
        o => panic!("no value to try for {o}"),
    }
}
/// The value for one kind of picture, where the usual one says nothing there.
fn choice(h: &str, o: &str) -> &'static str {
    match (h, o) { ("LogPlot", "PlotRange") => "{1, 50}", ("LogPlot", "ScalingFunctions") => "None", ("RegionPlot" | "StreamPlot" | "VectorPlot", "PlotRange") => "{0, 1}", ("NumberLinePlot", "PlotRange") => "{0, 3}", ("ContourPlot" | "ListContourPlot" | "DensityPlot" | "ListDensityPlot", "PlotRange") => "{0, 3/2}", ("ListLinePlot" | "DateListPlot" | "StackedListPlot", "Joined") => "False", ("DiscretePlot", "Filling") => "Top", ("Plot3D" | "ListPlot3D", "Axes") => "False", ("Graphics3D", "Axes") => "True", ("Graphics3D", "PlotRange") => "{0, 1}", ("ArrayPlot", "Mesh") => "All", ("SmoothHistogram", "Filling") => "Top", ("Histogram", "ChartLayout") => "\"Stacked\"", ("ListPlot3D" | "ListContourPlot" | "ListDensityPlot", "DataRange") => "{{0, 10}, {0, 5}}", ("BubbleChart", "ChartLabels") => "{\"p\", \"q\", \"r\"}", ("RadialAxisPlot", "PlotRange") => "{0, 10}", ("SectorChart", "ChartStyle") => "{Red, Blue}", _ => value(o) }
}
#[test]
fn every_option_that_is_named_changes_the_picture() {
    let mut wrong = vec![];
    for (h, call) in ALL {
        let plain = looks(&call.replace(", #", "")).unwrap_or_else(|e| panic!("{call}: {e}"));
        for o in known(h) {
            let v = choice(h, o);
            let src = call.replace('#', &format!("{o} -> {v}"));
            match (*h, o) {
                // These always join their points, and have a sentence for whoever wants to change it
                ("Plot" | "LogPlot", "Joined") => continue,
                // What the bars and the legend are called shows where there are two of them
                (_, "FillingStyle") => { let src = src.replace("FillingStyle", "Filling -> Axis, FillingStyle"); assert_ne!(looks(&src).unwrap(), looks(&call.replace('#', "Filling -> Axis")).unwrap(), "{src}"); continue }
                // How a colour is found shows only where there is a function of colours, and how a line bends only where there is a line
                (_, "ColorFunctionScaling" | "InterpolationOrder") => { let more = if o == "InterpolationOrder" { "Joined -> True" } else { "ColorFunction -> (GrayLevel[#/3] &)" }; assert_ne!(looks(&src.replace(o, &format!("{more}, {o}"))).unwrap(), looks(&call.replace('#', more)).unwrap(), "{src}"); continue }
                ("BarChart", "ChartLegends") | ("DensityPlot" | "ContourPlot" | "ArrayPlot", "PlotLegends") => continue,
                _ => {}
            }
            match looks(&src) {
                Err(e) => wrong.push(format!("{src}: {e}")),
                Ok(s) if s == plain => wrong.push(format!("{src} looks as if nothing had been asked")),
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
#[test]
fn any_two_options_go_together() {
    // Two options that are fine alone are fine together, and both can be seen: neither takes the other away in silence
    let mut wrong = vec![];
    for (h, call) in ALL {
        let picks: Vec<(&str, String)> = known(h).into_iter().map(|o| (o, format!("{o} -> {}", choice(h, o)))).collect();
        let alone: Vec<Option<String>> = picks.iter().map(|p| looks(&call.replace('#', &p.1)).ok()).collect();
        for i in 0..picks.len() {
            for j in 0..i {
                let (Some(a), Some(b)) = (&alone[i], &alone[j]) else { continue };
                let src = call.replace('#', &format!("{}, {}", picks[i].1, picks[j].1));
                match looks(&src) {
                    Err(e) if !(e.contains(picks[i].0) || e.contains(picks[j].0) || e.contains("logarithmic axis")) => wrong.push(format!("{src}: {e}")),
                    Ok(s) if (s == *a || s == *b) && a != b && *a != plain(call) && *b != plain(call) => wrong.push(format!("{src} shows only one of them")),
                    _ => {}
                }
            }
        }
    }
    assert!(wrong.is_empty(), "{} pairs\n{}", wrong.len(), wrong.join("\n"));
}
fn plain(call: &str) -> String {
    looks(&call.replace(", #", "")).unwrap()
}
/// A named colour is the same one in space as on paper, for surfaces, lines and points.
#[test]
fn colours_in_space() {
    use quod_graphics::scene::Paint;
    for (k, name) in ["Blue", "Orange", "Cyan", "Yellow", "Pink", "Green", "Purple", "Red"].into_iter().enumerate() {
        let s = of(&format!("Graphics3D[{{{name}, Sphere[], Line[{{{{0, 0, 0}}, {{1, 1, 1}}}}], Point[{{{{2, 0, 0}}}}]}}]")).expect("a picture");
        let View::Solid(s) = s.view else { panic!("{name} is flat") };
        assert!(s.surfaces.iter().all(|x| x.paint == Some(Paint::Series(k))) && s.curves[0].1 == Paint::Series(k) && s.points[0].1 == Paint::Series(k), "{name}");
    }
}
/// The condition of a region may speak of the place and of the value, as names and as numbers of places.
#[test]
fn the_value_has_a_say_in_the_region() {
    let covered = |c: &str| {
        let s = flat(&format!("DensityPlot[x + 2 y, {{x, -2, 2}}, {{y, -2, 2}}{c}]"));
        let Some(Item::Raster { nx, ny, rect, v, .. }) = s.items.iter().find(|i| matches!(i, Item::Raster { .. })) else { panic!("no colours") };
        let at = |x: f64, y: f64| v[((y - rect[2]) / (rect[3] - rect[2]) * *ny as f64) as usize * nx + ((x - rect[0]) / (rect[1] - rect[0]) * *nx as f64) as usize].is_finite();
        [at(1.5, 1.5), at(-1.5, 1.5), at(1.5, -1.5), at(-1.5, -1.5)]
    };
    assert_eq!(covered(""), [true; 4]);
    for (c, which) in [
        ("Function[{x, y, z}, z > 0]", [true, true, false, false]),
        ("Function[{y, x, h}, h > 2]", [true, false, false, false]),
        ("Function[{a, b}, a > 0]", [true, false, true, false]),
        ("#3 < 0 && #1 > 0 &", [false, false, true, false]),
        ("#2 > 0 &", [true, true, false, false]),
    ] { assert_eq!(covered(&format!(", RegionFunction -> ({c})")), which, "{c}") }
}
/// A curve given by an equation is cut at the border of the region, and what it cannot have is refused.
#[test]
fn half_a_circle() {
    let c = "ContourPlot[x^2 + y^2 == 1, {x, -2, 2}, {y, -2, 2}, ";
    for f in ["Function[{x, y}, x > 1/2]", "(#1 > 1/2 &)"] {
        let s = flat(&format!("{c}RegionFunction -> {f}]"));
        let p: Vec<[f64; 2]> = s.items.iter().filter_map(|i| if let Item::Lines { paths, .. } = i { Some(paths.concat()) } else { None }).flatten().collect();
        let (lo, top) = (p.iter().map(|q| q[0]).fold(9.0, f64::min), p.iter().map(|q| q[1]).fold(-9.0, f64::max));
        assert!((lo - 0.5).abs() < 1e-3 && (top - 0.75f64.sqrt()).abs() < 1e-3, "{f}: {lo} {top}");
    }
    assert!(of(&format!("{c}RegionFunction -> Function[{{x, y, z}}, z > 0]]")).is_err());
    assert!(of(&format!("{c}RegionFunction -> Function[{{x, y}}, x > 5]]")).is_err());
    assert!(of(&format!("{c}ContourLabels -> True]")).is_err());
}
