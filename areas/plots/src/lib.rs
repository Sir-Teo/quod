//! Pictures of numbers and of functions, with their options, and how people ask for a chart in words.
//!
//! Typical questions: bar chart of 3, 5, 2 | pie chart of rent 900, food 400, rest 300 | line graph of jan 3, feb 5, mar 4 |
//! histogram of 1, 2, 2, 3 | scatter plot of (1,2), (3,4) | BarChart[{3, 5, 2}, ChartStyle -> Red]
//! Truth: the scene as data, compared with places worked out by hand in quod-graphics/tests/options.rs; Python for shares
//! Traps: An option is used or refused by its name; a unit is kept as a label; a circle has no negative parts; more than eight
//! curves cannot be told apart; colours have to hold for people who do not see all of them, and in the dark
//! Later: pictures of the columns of a table by their names, maps
#![forbid(unsafe_code)]
use quod_area::layout::{self, Boxes, Grid, Side};
use quod_area::{Area, Basis::Exact, Entry};
use quod_expr::Expr;
mod data;

/// Pictures side by side, below each other or in rows.
fn several(e: &Expr) -> Result<Boxes, String> {
    let h = e.head_name().unwrap_or("");
    let (a, o) = layout::options(e);
    let usage = if h == "GraphicsGrid" { "GraphicsGrid[{{p, q}, {r, s}}]".to_string() } else { format!("{h}[{{p, q}}]") };
    let l = match &a[..] { [l] if l.is_list() && !l.is_empty() => l.args(), _ => return Err(format!("Write it as {usage}, where the letters are pictures")) };
    if let Some((k, _)) = o.iter().find(|(k, v)| !(matches!(k.as_str(), "Frame" | "Spacings" | "Alignment") || v.is_sym("Automatic") && k == "ImageSize")) {
        return Err(format!("The option {k} of {h} is not supported yet; write it into the pictures. These are: Alignment, Frame, Spacings"));
    }
    let of = |e: &Expr| Boxes::Of(e.clone());
    let rows = match h {
        "GraphicsRow" => vec![l.iter().map(of).collect()],
        "GraphicsColumn" => l.iter().map(|x| vec![of(x)]).collect(),
        _ => l.iter().map(|r| r.args_of("List").map(|r| r.iter().map(of).collect())).collect::<Option<_>>().ok_or(format!("Write it as {usage}, in rows"))?,
    };
    if o.is_empty() { return Ok(Boxes::Grid(Grid { sides: vec![Side::Left], ..Grid::of(rows) })) }
    layout::grid(h, rows, &o)
}
macro_rules! drawn {
    ($name:literal, $usage:literal, $($s:literal),+) => { Entry::picture($name, $usage).samples(&[$(($s, $s)),+]) };
}
macro_rules! together {
    ($name:literal, $usage:literal, $s:literal) => { Entry::layout($name, $usage, |e| several(e).ok()).why(|e| several(e).err()).held().samples(&[($s, $s)]) };
}
const HERE: &str = "the call that it gives is in the examples; quod-graphics draws it";
pub const AREA: Area = Area::new("plots", "Plots and charts", &[
    // ---------- pictures of data ----------
    drawn!("BarChart", "bars as long as their numbers; options such as ChartLabels, ChartStyle, ChartLayout, BarOrigin", "BarChart[{3, 5, 2}]", "BarChart[{3, 5, 2}, ChartLabels -> {\"a\", \"b\", \"c\"}, ChartStyle -> Red]"),
    drawn!("PieChart", "the parts of a whole as parts of a circle; options such as ChartLabels, ChartStyle", "PieChart[{3, 5, 2}]"),
    drawn!("RingChart", "a pie chart with a hole; options such as ChartLabels, ChartStyle", "RingChart[{3, 5, 2}]"),
    drawn!("BubbleChart", "circles at x and y whose area shows a third number; options ChartStyle, ChartLegends", "BubbleChart[{{1, 2, 3}, {4, 5, 6}}]"),
    drawn!("DateListPlot", "values over time, with dates on the axis: {date, value} for each, or the values and the day of the first", "DateListPlot[{{{2024, 1, 1}, 5}, {{2024, 1, 2}, 7}}]", "DateListPlot[{5, 7, 6}, {2024, 1, 1}]", "DateListPlot[{5, 7, 6}, {{2024, 1, 1}, Automatic, \"Month\"}, PlotLabel -> \"rain\"]"),
    drawn!("Histogram", "how many numbers lie in each stretch", "Histogram[{1, 2, 2, 3}]"),
    drawn!("BoxWhiskerChart", "the middle half of some numbers as a box, and how far the others reach", "BoxWhiskerChart[{1, 2, 3, 9}]"),
    drawn!("ListPlot", "dots at the values of a list, or at points; options such as Joined, Filling, PlotMarkers, PlotStyle", "ListPlot[{1, 4, 9}]", "ListPlot[{{1, 2}, {3, 5}}, Joined -> True]"),
    drawn!("ListLinePlot", "a line through the values of a list, or one for each of several lists", "ListLinePlot[{1, 4, 9}]", "ListLinePlot[{{1, 4}, {2, 3}}, PlotLegends -> {\"us\", \"them\"}]"),
    drawn!("ListLogPlot", "as ListPlot, with a logarithmic scale upwards", "ListLogPlot[{1, 10, 100}]"),
    drawn!("ListLogLogPlot", "as ListPlot, with two logarithmic scales", "ListLogLogPlot[{1, 10, 100}]"),
    drawn!("ListLogLinearPlot", "as ListPlot, with a logarithmic scale across", "ListLogLinearPlot[{1, 10, 100}]"),
    drawn!("ListPointPlot3D", "points in space", "ListPointPlot3D[{{1, 2, 3}, {2, 3, 1}}]"),
    drawn!("ArrayPlot", "a square for each number of a table, in a shade for its size; option ColorRules", "ArrayPlot[{{1, 0}, {0, 1}}]"),
    drawn!("MatrixPlot", "as ArrayPlot, with numbers for rows and columns, blue below 0 and red above", "MatrixPlot[{{1, -2}, {0, 3}}]"),
    drawn!("Graphics", "a picture made of points, lines, circles and text", "Graphics[{Red, Disk[{0, 0}, 1]}]"),
    drawn!("Graphics3D", "a picture made of balls, boxes, tubes and more in space", "Graphics3D[{Sphere[{0, 0, 0}, 1]}]"),
    // ---------- pictures of functions; Plot itself is a function of the kernel ----------
    drawn!("LogPlot", "a graph with a logarithmic scale upwards", "LogPlot[Exp[x], {x, 0, 5}]").held(),
    drawn!("LogLogPlot", "a graph with two logarithmic scales", "LogLogPlot[x^2, {x, 1, 100}]").held(),
    drawn!("LogLinearPlot", "a graph with a logarithmic scale across", "LogLinearPlot[Log[x], {x, 1, 100}]").held(),
    drawn!("DiscretePlot", "the values of a function at whole numbers", "DiscretePlot[n^2, {n, 1, 5}]").held(),
    drawn!("ParametricPlot", "the way of a point whose two coordinates are given", "ParametricPlot[{Cos[t], Sin[2 t]}, {t, 0, 6}]").held(),
    drawn!("PolarPlot", "a curve by its distance from the middle at each angle", "PolarPlot[Cos[2 t], {t, 0, 2 Pi}]").held(),
    drawn!("ContourPlot", "lines of equal height, or the curve of an equation; options such as Contours, ColorFunction, ContourStyle", "ContourPlot[x^2 + y^2 == 1, {x, -2, 2}, {y, -2, 2}]").held(),
    drawn!("DensityPlot", "the size of a function of two variables as a colour; option ColorFunction", "DensityPlot[x y, {x, -1, 1}, {y, -1, 1}]").held(),
    drawn!("RegionPlot", "where an inequality holds", "RegionPlot[x^2 + y^2 < 1, {x, -1, 1}, {y, -1, 1}]").held(),
    drawn!("VectorPlot", "arrows that show a field", "VectorPlot[{-y, x}, {x, -2, 2}, {y, -2, 2}]").held(),
    drawn!("StreamPlot", "the lines along which a field flows", "StreamPlot[{-y, x}, {x, -2, 2}, {y, -2, 2}]").held(),
    drawn!("Plot3D", "a function of two variables as a surface", "Plot3D[x y, {x, -1, 1}, {y, -1, 1}]").held(),
    drawn!("ParametricPlot3D", "a curve or a surface in space whose coordinates are given", "ParametricPlot3D[{Cos[t], Sin[t], t}, {t, 0, 6}]").held(),
    drawn!("ContourPlot3D", "the surface of an equation in three variables", "ContourPlot3D[x^2 + y^2 + z^2 == 1, {x, -1, 1}, {y, -1, 1}, {z, -1, 1}]").held(),
    drawn!("RevolutionPlot3D", "a curve turned about an axis", "RevolutionPlot3D[x^2, {x, 0, 1}]").held(),
    drawn!("SphericalPlot3D", "a surface by its distance from the middle in each direction", "SphericalPlot3D[1, {t, 0, Pi}, {p, 0, 2 Pi}]").held(),
    drawn!("Show", "several pictures in one, with the looks of the first", "Show[Plot[x, {x, 0, 1}], ListPlot[{{0, 0}, {1, 1}}]]").held(),
    drawn!("Legended", "a picture with names for its curves", "Legended[Plot[Sin[x], {x, 0, 6}], \"sine\"]", "Legended[ListLinePlot[{{1, 4}, {2, 3}}], {\"us\", \"them\"}]").held(),
    drawn!("Manipulate", "a picture with a slider for each letter that may change", "Manipulate[Plot[Sin[a x], {x, 0, 6}], {a, 1, 3}]").held(),
    together!("GraphicsRow", "pictures side by side", "GraphicsRow[{Plot[x, {x, 0, 1}], BarChart[{1, 2}]}]"),
    together!("GraphicsColumn", "pictures below each other", "GraphicsColumn[{Plot[x, {x, 0, 1}], BarChart[{1, 2}]}]"),
    together!("GraphicsGrid", "pictures in rows and columns", "GraphicsGrid[{{Plot[x, {x, 0, 1}], BarChart[{1, 2}]}}]"),
    // ---------- in words ----------
    Entry::kind("ChartData", "two or more numbers, perhaps each with a name", data::is_data).read(data::read).said(data::said)
        .samples(&[("3, 5, 2", "{3, 5, 2}"), ("rent 900, food 400, rest 300", "{\"rent\" -> 900, \"food\" -> 400, \"rest\" -> 300}"), ("jan 3 feb 5 mar 4", "{\"jan\" -> 3, \"feb\" -> 5, \"mar\" -> 4}"), ("costs: rent 900, food 400", "\"costs\" -> {\"rent\" -> 900, \"food\" -> 400}"), ("tea 3 kg, coffee 500 g", "{\"tea\" -> Quantity[3, \"kg\"], \"coffee\" -> Quantity[500, \"g\"]}")]),
    Entry::kind("ChartNumbers", "two or more numbers in a row", data::is_numbers).read(data::read_numbers).said(data::said).samples(&[("1, 4, 9, 16", "{1, 4, 9, 16}")]),
    Entry::kind("ChartPoints", "points such as (1, 2), (3, 4)", data::is_points).read(data::read_points).said(data::said_points).samples(&[("(1, 2), (3, 4), (5, 1)", "{{1, 2}, {3, 4}, {5, 1}}")]),
    Entry::kind("ChartMatrix", "rows of numbers", data::is_matrix).read(data::read_matrix).said(data::said_rows).samples(&[("{{1, 2}, {3, 4}}", "{{1, 2}, {3, 4}}"), ("1 2; 3 4", "{{1, 2}, {3, 4}}")]),
    Entry::kind("ChartColour", "the name of a colour, such as red", data::is_colour).read(data::read_colour).samples(&[("red", "Red"), ("grey", "Gray")]),
    Entry::kind("PictureTitle", "what stands above a picture", |e| e.is_sym("Automatic") || e.as_str().is_some_and(|t| !t.is_empty())).read(|t| Some(Expr::str(t.trim().trim_matches('"'))).filter(|t| t.as_str().is_some_and(|t| !t.is_empty()))).samples(&[("Costs in 2024", "\"Costs in 2024\"")]),
    Entry::run("BarsOf[data: ChartData, title: PictureTitle = Automatic, colour: ChartColour = Automatic] -> BarChart", "a bar chart of numbers, with their names", Exact, data::standing).cite(HERE)
        .ask(&["(bar chart|bar graph|bar plot|bar diagram|column chart|column graph|barchart|bargraph) of {data}", "(bar chart|bar graph|bar plot|bar diagram|column chart|column graph|barchart|bargraph) (for|with|from|showing|) {data}", "(make|draw|create|show|plot|give|do) [me] [a] (bar chart|bar graph|bar plot|bar diagram|column chart|column graph|barchart|bargraph) (of|for|with|from|showing|) {data}", "{data} (as|in) [a] (bar chart|bar graph|bar plot|bar diagram|column chart|column graph|barchart|bargraph)", "(show|compare|display|visualize|visualise|put|plot|draw) {data} (as|in) [a] (bar chart|bar graph|bar plot|bar diagram|column chart|column graph|barchart|bargraph)", "(bar chart|bar graph|bar plot|bar diagram|column chart|column graph|barchart|bargraph) (of|for|with|from|showing|) {data} (titled|called|named) {title}", "(bar chart|bar graph|bar plot|bar diagram|column chart|column graph|barchart|bargraph) (of|for|with|from|showing|) {data} with [the] title {title}", "(bar chart|bar graph|bar plot|bar diagram|column chart|column graph|barchart|bargraph) (of|for|with|from|showing|) {data} in {colour}", "{colour} (bar|column) (chart|graph) (of|for|with|from) {data}"])
        .examples(&[("bar chart of 3, 5, 2", "BarChart[{3, 5, 2}, LabelingFunction -> Above]"), ("bar chart of sales: 3, 5, 2", "BarChart[{3, 5, 2}, PlotLabel -> \"sales\", LabelingFunction -> Above]"), ("bar chart of tea 3 kg, coffee 500 g", "BarChart[{3, 1/2}, ChartLabels -> {\"tea\", \"coffee\"}, AxesLabel -> {None, \"kg\"}, LabelingFunction -> Above]"),
            ("bar graph of apples 3, pears 5 in red", "BarChart[{3, 5}, ChartLabels -> {\"apples\", \"pears\"}, ChartStyle -> Red, LabelingFunction -> Above]"), ("bar chart of 3, 5, 2 titled Sales", "BarChart[{3, 5, 2}, PlotLabel -> \"Sales\", LabelingFunction -> Above]"),
            ("BarsOf[{Quantity[3, \"kg\"], Quantity[2, \"m\"]}]", "refused can't be converted"), ("BarsOf[{Quantity[3, \"kg\"], 2}]", "refused some have none")]),
    Entry::run("LyingBarsOf[data: ChartData, title: PictureTitle = Automatic, colour: ChartColour = Automatic] -> BarChart", "a bar chart whose bars lie, which leaves room for long names", Exact, data::lying).cite(HERE)
        .ask(&["horizontal (bar chart|bar graph|bar plot|barchart) of {data}", "horizontal (bar chart|bar graph|bar plot|barchart) (for|with|from|showing|) {data}", "(make|draw|create|show|plot|give|do) [me] [a] horizontal (bar chart|bar graph|bar plot|barchart) (of|for|with|from|showing|) {data}", "{data} (as|in) [a] horizontal (bar chart|bar graph|bar plot|barchart)", "(show|compare|display|visualize|visualise|put|plot|draw) {data} (as|in) [a] horizontal (bar chart|bar graph|bar plot|barchart)", "horizontal (bar chart|bar graph|bar plot|barchart) (of|for|with|from|showing|) {data} (titled|called|named) {title}", "horizontal (bar chart|bar graph|bar plot|barchart) (of|for|with|from|showing|) {data} with [the] title {title}", "horizontal (bar chart|bar graph|bar plot|barchart) (of|for|with|from|showing|) {data} in {colour}"])
        .examples(&[("horizontal bar chart of 3, 5, 2", "BarChart[{3, 5, 2}, LabelingFunction -> Above, BarOrigin -> Left]")]),
    Entry::run("PieOf[data: ChartData, title: PictureTitle = Automatic] -> PieChart", "a pie chart: what part of the whole each number is", Exact, data::pie).cite(HERE)
        .ask(&["(pie chart|pie graph|pie diagram|piechart|circle graph|circle chart) of {data}", "(pie chart|pie graph|pie diagram|piechart|circle graph|circle chart|pie) (for|with|from|showing|) {data}", "(make|draw|create|show|plot|give|do) [me] [a] (pie chart|pie graph|pie diagram|piechart|circle graph|circle chart) (of|for|with|from|showing|) {data}", "{data} (as|in) [a] (pie chart|pie graph|pie diagram|piechart|circle graph|circle chart)", "(show|compare|display|visualize|visualise|put|plot|draw) {data} (as|in) [a] (pie chart|pie graph|pie diagram|piechart|circle graph|circle chart)", "(pie chart|pie graph|pie diagram|piechart|circle graph|circle chart) (of|for|with|from|showing|) {data} (titled|called|named) {title}", "(pie chart|pie graph|pie diagram|piechart|circle graph|circle chart) (of|for|with|from|showing|) {data} with [the] title {title}"])
        .examples(&[("pie chart of rent 900, food 400, rest 300", "PieChart[{900, 400, 300}, ChartLabels -> {\"rent\", \"food\", \"rest\"}]"), ("pie chart of 40% yes, 60% no", "PieChart[{40, 60}, ChartLabels -> {\"yes\", \"no\"}, PlotLabel -> \"in %\"]"), ("3, 5, 2 as a pie chart", "PieChart[{3, 5, 2}]"),
            ("PieOf[{3, -1}]", "refused cannot be negative"), ("PieOf[{0, 0}]", "refused nothing to share out"), ("pie chart of a 3, b 1 titled Votes", "PieChart[{3, 1}, ChartLabels -> {\"a\", \"b\"}, PlotLabel -> \"Votes\"]")]),
    Entry::run("RingOf[data: ChartData, title: PictureTitle = Automatic] -> RingChart", "a donut chart: a pie chart with a hole", Exact, data::ring).cite(HERE)
        .ask(&["(donut chart|doughnut chart|ring chart|donut graph|doughnut graph|donut plot|donut) (of|for|with|from|showing|) {data}", "(make|draw|create|show|plot|give|do) [me] [a] (donut chart|doughnut chart|ring chart|donut graph|doughnut graph|donut plot|donut) (of|for|with|from|showing|) {data}", "{data} (as|in) [a] (donut chart|doughnut chart|ring chart|donut graph|doughnut graph|donut plot|donut)", "(donut chart|doughnut chart|ring chart|donut graph|doughnut graph|donut plot|donut) (of|for|with|from|showing|) {data} (titled|called|named) {title}"])
        .examples(&[("donut chart of rent 900, food 400, rest 300", "RingChart[{900, 400, 300}, ChartLabels -> {\"rent\", \"food\", \"rest\"}]"), ("RingOf[{3, -1}]", "refused cannot be negative")]),
    Entry::kind("DatedNumbers", "numbers with a day each", data::is_dated).read(data::read_dated).said(data::said).samples(&[("2024-01-01 5, 2024-01-02 7", "{\"2024-01-01\" -> 5, \"2024-01-02\" -> 7}")]),
    Entry::run("OverTime[data: DatedNumbers, title: PictureTitle = Automatic, colour: ChartColour = Automatic] -> DateListPlot", "numbers over the days that they belong to", Exact, data::line).cite(HERE)
        .ask(&["(plot|graph|chart|draw|show|visualize|visualise) {data}", "(plot|graph|chart|draw|show) (the|my|) (data|values|numbers|time series) {data}", "(plot|graph|chart|time series|time series plot|time series chart|timeline) of {data}", "(time series|time series plot|time series chart) {data}", "(plot|graph|chart|draw) {data} in {colour}"])
        .examples(&[("plot 2024-01-01 5, 2024-01-02 7, 2024-01-05 6", "DateListPlot[{{\"2024-01-01\", 5}, {\"2024-01-02\", 7}, {\"2024-01-05\", 6}}]"), ("plot temperature 2024-01-01 5, 2024-01-02 7", "DateListPlot[{{\"2024-01-01\", 5}, {\"2024-01-02\", 7}}, PlotLabel -> \"temperature\"]")]),
    Entry::run("BubblesOf[rows: ChartMatrix, title: PictureTitle = Automatic] -> BubbleChart", "circles at x and y, as large as a third number says", Exact, data::bubbles).cite(HERE)
        .ask(&["(bubble chart|bubble plot|bubble graph) (of|for|with|from|showing|) {rows}", "(make|draw|create|show|plot|give|do) [me] [a] (bubble chart|bubble plot|bubble graph) (of|for|with|from|showing|) {rows}", "{rows} (as|in) [a] (bubble chart|bubble plot|bubble graph)", "(bubble chart|bubble plot|bubble graph) (of|for|with|from|showing|) {rows} (titled|called|named) {title}"])
        .examples(&[("bubble chart of 1 2 3; 4 5 6", "BubbleChart[{{1, 2, 3}, {4, 5, 6}}]"), ("bubble chart of {{1, 2, 3}, {4, 5, 6}} titled Towns", "BubbleChart[{{1, 2, 3}, {4, 5, 6}}, PlotLabel -> \"Towns\"]"), ("BubblesOf[{{1, 2}, {3, 4}}]", "refused three numbers")]),
    Entry::run("LineOf[data: ChartData, title: PictureTitle = Automatic, colour: ChartColour = Automatic] -> ListLinePlot", "a line through numbers in their order", Exact, data::line).cite(HERE)
        .ask(&["(line chart|line graph|line plot|line diagram|linechart) of {data}", "(line chart|line graph|line plot|line diagram|linechart) (for|with|from|showing|) {data}", "(make|draw|create|show|plot|give|do) [me] [a] (line chart|line graph|line plot|line diagram|linechart) (of|for|with|from|showing|) {data}", "{data} (as|in) [a] (line chart|line graph|line plot|line diagram|linechart)", "(show|compare|display|visualize|visualise|put|plot|draw) {data} (as|in) [a] (line chart|line graph|line plot|line diagram|linechart)", "(line chart|line graph|line plot|line diagram|linechart) (of|for|with|from|showing|) {data} (titled|called|named) {title}", "(line chart|line graph|line plot|line diagram|linechart) (of|for|with|from|showing|) {data} with [the] title {title}", "(line chart|line graph|line plot|line diagram|linechart) (of|for|with|from|showing|) {data} in {colour}"])
        .examples(&[("line chart of 3, 4, 9", "ListLinePlot[{3, 4, 9}]"), ("line chart of 2024-01 3 kg, 2024-02 4 kg", "DateListPlot[{{\"2024-01\", 3}, {\"2024-02\", 4}}, AxesLabel -> {None, \"kg\"}]"), ("line graph of jan 3, feb 5, mar 4", "ListLinePlot[{3, 5, 4}, Ticks -> {{{1, \"jan\"}, {2, \"feb\"}, {3, \"mar\"}}, Automatic}]")]),
    Entry::run("HistogramOf[data: ChartData, title: PictureTitle = Automatic, colour: ChartColour = Automatic] -> Histogram", "how often numbers lie in each stretch", Exact, data::histogram).cite(HERE)
        .ask(&["histogram of {data}", "histogram (for|with|from|showing|) {data}", "(make|draw|create|show|plot|give|do) [me] [a] histogram (of|for|with|from|showing|) {data}", "{data} (as|in) [a] histogram", "(show|compare|display|visualize|visualise|put|plot|draw) {data} (as|in) [a] histogram", "histogram (of|for|with|from|showing|) {data} (titled|called|named) {title}", "histogram (of|for|with|from|showing|) {data} with [the] title {title}", "histogram (of|for|with|from|showing|) {data} in {colour}"])
        .examples(&[("histogram of 1, 2, 2, 3", "Histogram[{1, 2, 2, 3}]"), ("HistogramOf[{\"a\" -> 1, \"b\" -> 2}]", "refused no place for names")]),
    Entry::run("BoxesOf[data: ChartData, title: PictureTitle = Automatic, colour: ChartColour = Automatic] -> BoxWhiskerChart", "a box plot: the middle half of the numbers, and how far the others reach", Exact, data::boxes).cite(HERE)
        .ask(&["(box plot|boxplot|box-plot|box chart|box and whisker plot|box and whiskers plot|box-and-whisker plot|box and whisker chart|box and whisker diagram) of {data}", "(box plot|boxplot|box-plot|box chart|box and whisker plot|box and whiskers plot|box-and-whisker plot|box and whisker chart|box and whisker diagram) (for|with|from|showing|) {data}", "(make|draw|create|show|plot|give|do) [me] [a] (box plot|boxplot|box-plot|box chart|box and whisker plot|box and whiskers plot|box-and-whisker plot|box and whisker chart|box and whisker diagram) (of|for|with|from|showing|) {data}", "{data} (as|in) [a] (box plot|boxplot|box-plot|box chart|box and whisker plot|box and whiskers plot|box-and-whisker plot|box and whisker chart|box and whisker diagram)", "(show|compare|display|visualize|visualise|put|plot|draw) {data} (as|in) [a] (box plot|boxplot|box-plot|box chart|box and whisker plot|box and whiskers plot|box-and-whisker plot|box and whisker chart|box and whisker diagram)", "(box plot|boxplot|box-plot|box chart|box and whisker plot|box and whiskers plot|box-and-whisker plot|box and whisker chart|box and whisker diagram) (of|for|with|from|showing|) {data} (titled|called|named) {title}", "(box plot|boxplot|box-plot|box chart|box and whisker plot|box and whiskers plot|box-and-whisker plot|box and whisker chart|box and whisker diagram) (of|for|with|from|showing|) {data} with [the] title {title}", "(box plot|boxplot|box-plot|box chart|box and whisker plot|box and whiskers plot|box-and-whisker plot|box and whisker chart|box and whisker diagram) (of|for|with|from|showing|) {data} in {colour}"])
        .examples(&[("box plot of 1, 2, 3, 9", "BoxWhiskerChart[{1, 2, 3, 9}]")]),
    Entry::run("ScatterOf[points: ChartPoints, title: PictureTitle = Automatic, colour: ChartColour = Automatic] -> ListPlot", "a dot for each point", Exact, data::scatter).cite(HERE)
        .ask(&["(scatter plot|scatter chart|scatter graph|scatter diagram|scatterplot) of {points}", "(scatter plot|scatter chart|scatter graph|scatter diagram|scatterplot) (for|with|from|showing|) {points}", "(make|draw|create|show|plot|give|do) [me] [a] (scatter plot|scatter chart|scatter graph|scatter diagram|scatterplot) (of|for|with|from|showing|) {points}", "{points} (as|in) [a] (scatter plot|scatter chart|scatter graph|scatter diagram|scatterplot)", "(show|compare|display|visualize|visualise|put|plot|draw) {points} (as|in) [a] (scatter plot|scatter chart|scatter graph|scatter diagram|scatterplot)", "(scatter plot|scatter chart|scatter graph|scatter diagram|scatterplot) (of|for|with|from|showing|) {points} (titled|called|named) {title}", "(scatter plot|scatter chart|scatter graph|scatter diagram|scatterplot) (of|for|with|from|showing|) {points} with [the] title {title}", "(scatter plot|scatter chart|scatter graph|scatter diagram|scatterplot) (of|for|with|from|showing|) {points} in {colour}", "(plot|draw|graph|show|mark) [the] (points|point|dots) {points}", "(plot|draw|graph) {points}"])
        .examples(&[("scatter plot of (1,2), (3,4), (5,1)", "ListPlot[{{1, 2}, {3, 4}, {5, 1}}]"), ("plot the points (1, 2) and (3, 4)", "ListPlot[{{1, 2}, {3, 4}}]")]),
    Entry::run("LineThrough[points: ChartPoints, title: PictureTitle = Automatic, colour: ChartColour = Automatic] -> ListLinePlot", "a line from point to point", Exact, data::through).cite(HERE)
        .ask(&["line (chart|graph|plot) (of|for|with|from|through|) {points}", "(make|draw|create|show|plot) [me] [a] line (chart|graph|plot|) (of|for|with|from|through|) {points}", "(connect|join) [the] (points|dots|) {points}", "line (chart|graph|plot) (of|for|with|from|through|) {points} in {colour}", "line (chart|graph|plot) (of|for|with|from|through|) {points} (titled|called|named) {title}"])
        .examples(&[("line graph of (1, 2), (3, 4), (5, 1)", "ListLinePlot[{{1, 2}, {3, 4}, {5, 1}}]")]),
    Entry::run("HeatMapOf[rows: ChartMatrix, title: PictureTitle = Automatic] -> MatrixPlot", "a coloured square for each number of a table", Exact, data::heat).cite(HERE)
        .ask(&["(heat map|heatmap|matrix plot|array plot) of {rows}", "(heat map|heatmap|matrix plot|array plot) (for|with|from|showing|) {rows}", "(make|draw|create|show|plot|give|do) [me] [a] (heat map|heatmap|matrix plot|array plot) (of|for|with|from|showing|) {rows}", "{rows} (as|in) [a] (heat map|heatmap|matrix plot|array plot)", "(show|compare|display|visualize|visualise|put|plot|draw) {rows} (as|in) [a] (heat map|heatmap|matrix plot|array plot)", "(heat map|heatmap|matrix plot|array plot) (of|for|with|from|showing|) {rows} (titled|called|named) {title}", "(heat map|heatmap|matrix plot|array plot) (of|for|with|from|showing|) {rows} with [the] title {title}"])
        .examples(&[("heat map of {{1, 2}, {3, 4}}", "MatrixPlot[{{1, 2}, {3, 4}}]"), ("heatmap of 1 2; 3 4", "MatrixPlot[{{1, 2}, {3, 4}}]")]),
    Entry::run("DotsOf[data: ChartNumbers, title: PictureTitle = Automatic] -> ListPlot", "a dot for each number, in their order", Exact, data::dots).cite(HERE)
        .ask(&["(plot|graph|draw|show) the (data|numbers|values|list|points) {data}", "(plot|graph|draw) {data}", "(plot|graph) of [the] (data|numbers|values|list|) {data}", "(draw|make|show) [me] [a] (graph|plot) of [the] (data|numbers|values|list|) {data}"])
        .examples(&[("plot the numbers 1, 4, 9, 16", "ListPlot[{1, 4, 9, 16}, Filling -> Axis]"), ("plot 3, 5, 2", "ListPlot[{3, 5, 2}, Filling -> Axis]")]),
    Entry::run("StackedBarsOf[rows: ChartMatrix, title: PictureTitle = Automatic] -> BarChart", "bars on top of each other, one pile for each row", Exact, data::stacked).cite(HERE)
        .ask(&["stacked (bar chart|bar graph|column chart|barchart) (of|for|with|from|) {rows}", "(make|draw|create|show) [me] [a] stacked (bar chart|bar graph|column chart) (of|for|with|from|) {rows}", "{rows} as [a] stacked (bar chart|bar graph|column chart)", "stacked (bar chart|bar graph|column chart) (of|for|with|from) {rows} (titled|called|named) {title}"])
        .examples(&[("stacked bar chart of 1 2; 3 4", "BarChart[{{1, 2}, {3, 4}}, ChartLayout -> \"Stacked\"]")]),
    Entry::run("GroupedBarsOf[rows: ChartMatrix, title: PictureTitle = Automatic] -> BarChart", "bars side by side in groups, one group for each row", Exact, data::grouped).cite(HERE)
        .ask(&["grouped (bar chart|bar graph|column chart|barchart) (of|for|with|from|) {rows}", "(bar chart|bar graph|column chart) (of|for|with|from) {rows}", "(make|draw|create|show) [me] [a] grouped (bar chart|bar graph|column chart) (of|for|with|from|) {rows}", "{rows} as [a] grouped (bar chart|bar graph|column chart)", "grouped (bar chart|bar graph|column chart) (of|for|with|from) {rows} (titled|called|named) {title}"])
        .examples(&[("grouped bar chart of 1 2; 3 4", "BarChart[{{1, 2}, {3, 4}}]")]),
    // ---------- not yet ----------
    Entry::planned("DateHistogram[data: Any] -> Picture", "how many days lie in each month or year"),
    Entry::planned("SectorChart[data: Any] -> Picture", "parts of a circle with different radius"),
    Entry::planned("SmoothHistogram[data: Any] -> Picture", "an estimate of the density behind some numbers"),
    Entry::planned("ListDensityPlot[data: Any] -> Picture", "colours between values that are given at points; MatrixPlot shows a table without anything between"),
    Entry::planned("ListContourPlot[data: Any] -> Picture", "lines of equal height between values that are given at points"),
    Entry::planned("ListPlot3D[data: Any] -> Picture", "a surface through values that are given at points"),
    Entry::planned("ListStreamPlot[data: Any] -> Picture", "flow lines of a field that is given at points"),
    Entry::planned("ComplexPlot[f: Any, range: Any] -> Picture", "a complex function in colours"),
    Entry::planned("StackedListPlot[data: Any] -> Picture", "lines on top of each other; BarChart with ChartLayout -> \"Stacked\" does it with bars"),
    Entry::planned("PairedBarChart[left: Any, right: Any] -> Picture", "two sets of bars back to back"),
    Entry::planned("WordCloud[text: Any] -> Picture", "words in sizes that show how often they come"),
    Entry::planned("TimelinePlot[data: Any] -> Picture", "events along a line of time"),
]);
