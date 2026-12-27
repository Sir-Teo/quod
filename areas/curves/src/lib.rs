//! Curves and surfaces with a name, fractals, tilings, knots, and the special functions that the kernel does not have.
//!
//! Typical questions: plot a cardioid | area of an astroid with a = 3 cm | draw a koch snowflake | perimeter of a koch snowflake
//! after 5 steps | is -1 in the mandelbrot set | which regular polygons tile the plane | jones polynomial of the trefoil |
//! second zero of the bessel function J1 | branch cut of the logarithm
//! Truth: points against equations and lengths and areas by integration, all with mpmath 1.3; tilings by counting the tiles over
//! 2,000 points; polynomials of knots against the Knot Atlas and by two ways that have to agree; zeros and integrals with mpmath
//! Traps: what the letter a means in a curve (the equation is always said), a rose with 6 petals, black dots of a picture that
//! do not prove that a number belongs to a set, parameter m or modulus k, the mirror image of a knot
//! Later: links, knots from a drawing, Mathieu, Heun and Meijer functions
#![forbid(unsafe_code)]
use quod_area::{unit, Area, Basis::Exact, Basis::Machine, Entry};
mod escape;
mod fractals;
mod knots;
mod named;
mod special;
mod surfaces;
mod tilings;
mod tool;

const MPMATH: &str = "Tested with mpmath 1.3";
const SHAPES: &str = "Points against the equation, lengths and areas by integration, with mpmath 1.3";
const KNOTS: &str = "The Knot Atlas, https://katlas.org, read on 2026-12-27; the polynomials are worked out here and agree with it";
const GRUNBAUM: &str = "Angles around a corner; a test counts the tiles over 2,000 points and the polygons around every corner";

macro_rules! draw {
    () => { "(plot|draw|sketch|graph|show|picture of|show me|draw me|graph of|plot of|image of|drawing of|sketch of)" };
}
macro_rules! size {
    () => { "[(with|for|whose|where)] [(size|radius|)] (a =|a of|a|a is) {a}" };
}
macro_rules! arch {
    () => { " of (one arch of a|one arch of the|an arch of a|an arch of the|the arch of a) {curve}" };
}

pub const AREA: Area = Area::new("curves", "Curves, fractals, tilings and knots", &[
    // ---------- kinds ----------
    Entry::kind("NamedCurve", "a curve in the plane with a name, such as cardioid, astroid or cycloid", named::is).read(named::read_name).names(named::names).samples(&[("cardioid", "\"cardioid\""), ("lemniscate of bernoulli", "\"lemniscate\""), ("cycloid", "\"cycloid\"")]),
    Entry::kind("CurveAlone", "the name of a curve that stands alone", |e| tool::is_told(e, "NamedCurveFacts", "curve")).read(|t| alone(t, named::read_name, "NamedCurveFacts")).names(named::names).short(first).cards(&[("Picture", "NamedCurvePlot[Last[First[#]]]")]).samples(&[("cardioid", "NamedCurveFacts[\"cardioid\"]")]),
    Entry::kind("SurfaceAlone", "the name of a surface that stands alone", |e| tool::is_told(e, "NamedSurfaceFacts", "surface")).read(|t| alone(t, surfaces::read_name, "NamedSurfaceFacts")).names(surfaces::names).short(first).cards(&[("Picture", "NamedSurfacePlot[Last[First[#]]]")]).samples(&[("mobius strip", "NamedSurfaceFacts[\"Möbius strip\"]")]),
    Entry::kind("FractalAlone", "the name of a fractal that stands alone", |e| tool::is_told(e, "FractalFacts", "fractal")).read(|t| alone(t, fractals::read_name, "FractalFacts")).names(fractals::names).short(first).cards(&[("Picture", "FractalPlot[Last[First[#]]]")]).samples(&[("koch snowflake", "FractalFacts[\"Koch snowflake\"]")]),
    Entry::kind("KnotAlone", "the name of a knot that stands alone", |e| tool::is_told(e, "KnotFacts", "knot")).read(|t| alone(t, knots::read_name, "KnotFacts")).names(knots::names).short(first).cards(&[("Picture", "KnotPlot[Last[First[#]]]")]).samples(&[("trefoil knot", "KnotFacts[\"trefoil\"]")]),
    Entry::kind("NamedSurface", "a surface with a name, such as Möbius strip, catenoid or saddle", surfaces::is).read(surfaces::read_name).names(surfaces::names).samples(&[("mobius strip", "\"Möbius strip\""), ("catenoid", "\"catenoid\"")]),
    Entry::kind("Fractal", "a fractal with a name, such as Koch snowflake, Sierpinski triangle or dragon curve", fractals::is).read(fractals::read_name).names(fractals::names).samples(&[("koch snowflake", "\"Koch snowflake\""), ("sierpinski triangle", "\"Sierpinski triangle\""), ("cantor set", "\"Cantor set\"")]),
    Entry::kind("Tiling", "a tiling of the plane: triangles, squares, hexagons, one of the eight with several polygons, or Penrose", tilings::is).read(tilings::read_name).samples(&[("hexagons", "\"hexagons\""), ("penrose", "\"Penrose\""), ("octagons and squares", "\"octagons and squares\"")]),
    Entry::kind("CornerCount", "a regular polygon by its name or the number of its corners", tilings::is_corners).read(tilings::read_corners).said(tilings::said_corners).samples(&[("regular pentagons", "5"), ("octagon", "8")]),
    Entry::kind("Knot", "a knot by its name or number, or a braid such as {-1, 2, -1, 2} whose ends are joined", knots::is).read(knots::read_name).names(knots::names).samples(&[("trefoil knot", "\"trefoil\""), ("figure eight knot", "\"figure-eight knot\"")]),
    Entry::kind("SpecialFunction", "a function with a name, such as Gamma, Log or BesselJ", special::is).read(special::read_name).samples(&[("logarithm", "\"Log\""), ("gamma function", "\"Gamma\"")]),
    Entry::kind("CurveSize", "the size of a curve or a figure, with or without a unit, or a letter for it", |e| e.as_sym().is_some() || is_size(e)).read(|t| unit::exact(t.trim()).or_else(|| unit::read(t)).filter(is_size)).samples(&[("3 cm", "Quantity[3, \"cm\"]"), ("2", "2")]),
    Entry::kind("FractalSteps", "how many steps: a whole number, or a letter for it", |e| e.as_sym().is_some() || e.as_i64().is_some_and(|n| n >= 0)).read(|t| t.trim().parse::<i64>().ok().filter(|n| *n >= 0).map(quod_expr::Expr::from)).samples(&[("5", "5")]),
    Entry::kind("PenPlace", "how far the pen is from the middle of the wheel", |e| e.is_sym("Automatic") || quod_area::draw::num(e).is_some_and(|x| x >= 0.0)).read(|t| unit::exact(t.trim())).samples(&[("2", "2")]),
    Entry::kind("HeadStart", "how far one swing is ahead of the other: an angle such as 90 deg, or a number in radians", is_start).read(|t| unit::read(t).or_else(|| quod_expr::parse_math(t).ok()).filter(is_start)).samples(&[("90 deg", "Quantity[90, \"deg\"]"), ("1", "1")]),
    Entry::kind("NthOne", "which one: first, second, 3rd or 12th", |e| e.as_i64().is_some_and(|k| k > 0)).read(special::nth).said(special::said_nth).samples(&[("first", "1"), ("3rd", "3")]),

    // ---------- plane curves ----------
    Entry::run("NamedCurvePlot[curve: NamedCurve, a: Size = 1] -> Drawing", "the picture of a curve with a name; its size can be pulled", Machine, named::plot).cite(SHAPES)
        .ask(&[concat!(draw!(), " (a|an|the|) {curve}"), concat!(draw!(), " (a|an|the|) curve {curve}"), "what does (a|an|the|) {curve} look like", concat!(draw!(), " (a|an|the|) {curve} (with|for) [size] a = {a}")])
        .cards(&[("Equation", "CurveEquation[curve]"), ("Everything about it", "NamedCurveFacts[curve]")])
        .examples(&[("plot a cardioid", "NamedCurvePlot[\"cardioid\", 1]"), ("Head[NamedCurvePlot[\"astroid\"]]", "Drawing"), ("Part[NamedCurvePlot[\"astroid\", 3], 2, 1]", "\"range\" -> {{-5.6, 5.6}, {-5.6, 5.6}}"), ("NamedCurvePlot[\"cardioid\", -1]", "refused above 0")]),
    Entry::run("CurveEquation[curve: NamedCurve] -> Any", "the equation of a curve with a name; the letter a is its size", Exact, named::equation).cite(SHAPES)
        .ask(&["(equation|formula|polar equation|cartesian equation) (of|for) (a|an|the|) {curve}"]).cards(&[("Picture", "NamedCurvePlot[curve]"), ("Points", "CurveParametric[curve]")])
        .examples(&[("equation of a cardioid", "r == a (1 + Cos[t])"), ("CurveEquation[\"folium of Descartes\"]", "x^3 + y^3 == 3 a x y")]),
    Entry::run("CurveParametric[curve: NamedCurve] -> List", "the points of a curve with a name, as x and y for a number t", Exact, named::points).cite(SHAPES)
        .ask(&["(parametric equation|parametric equations|parametrization|parametric form) (of|for) (a|an|the|) {curve}"]).cards(&[("Picture", "NamedCurvePlot[curve]")])
        .examples(&[("parametric equations of a cycloid", "{a (t - Sin[t]), a (1 - Cos[t])}")]),
    Entry::run("NamedCurveArea[curve: NamedCurve, a: CurveSize = a] -> Any", "the area that a curve with a name encloses, from its size a", Exact, named::area).cite(SHAPES)
        .ask(&["(area|area inside|area enclosed by|area bounded by|area under) (of|) (a|an|the|) {curve}", concat!("(area|area inside|area enclosed by|area bounded by|area under) (of|) (a|an|the|) {curve} ", size!()), concat!("(area|area under)", arch!()), concat!("(area|area under)", arch!(), " ", size!()), "area under (one arch of a|one arch of the|an arch of a) {curve}"]).cards(&[("Picture", "NamedCurvePlot[curve]"), ("Length", "NamedCurveLength[curve, a]")])
        .examples(&[("area of an astroid", "3 Pi a^2/8"), ("area of a cardioid with a = 2 cm", "Quantity[6 Pi, \"cm^2\"]"), ("NamedCurveArea[\"lemniscate\", 3]", "9"), ("area under one arch of a cycloid", "3 Pi a^2"), ("NamedCurveArea[\"catenary\"]", "refused does not enclose")]),
    Entry::run("NamedCurveLength[curve: NamedCurve, a: CurveSize = a] -> Any", "how long a closed curve with a name is, or one arch of a cycloid", Exact, named::length).cite(SHAPES)
        .ask(&["(length|arc length|perimeter|circumference) of (a|an|the|) {curve}", concat!("(length|arc length|perimeter|circumference) of (a|an|the|) {curve} ", size!()), concat!("(length|arc length)", arch!()), concat!("(length|arc length)", arch!(), " ", size!()), "how long is (a|an|the|one arch of a) {curve}"]).cards(&[("Picture", "NamedCurvePlot[curve]"), ("Area", "NamedCurveArea[curve, a]")])
        .examples(&[("length of a cardioid", "8 a"), ("length of an astroid with a = 5", "30"), ("NamedCurveLength[\"lemniscate\", 1]", "4 EllipticK[-1]"), ("NamedCurveLength[\"catenary\"]", "refused has no end")]),
    Entry::run("NamedCurveFacts[curve: NamedCurve] -> List", "equation, points, length and area of a curve with a name", Exact, named::facts).cite(SHAPES)
        .ask(&["(facts about|properties of|about) (a|an|the|) {curve}"]).cards(&[("Picture", "NamedCurvePlot[curve]")])
        .examples(&[("facts about the cardioid", "{\"curve\" -> \"cardioid\", \"equation\" -> r == a (1 + Cos[t]), \"points\" -> {a (1 + Cos[t]) Cos[t], a (1 + Cos[t]) Sin[t]}, \"length\" -> 8 a, \"area\" -> 3 Pi a^2/2}")]),
    Entry::run("NamedCurves[] -> List", "the curves in the plane that are known by name", Exact, named::all).cite(SHAPES).ask(&["(list of|all|list the|names of) (named curves|famous curves|plane curves|special curves)"]).examples(&[("NamedCurves[][[1]]", "\"cardioid\""), ("NamedCurves[][[-1]]", "\"bicorn\""), ("Length[NamedCurves[]] > 20", "True")]),
    Entry::run("RoseCurvePlot[petals: Integer] -> Drawing", "a rose curve with so many petals", Machine, named::rose).cite("r = a Cos[k t] has k petals for an odd k and 2 k for an even one; counted in the picture")
        .ask(&[concat!(draw!(), " (a|the|) (rose curve|rose|polar rose|rhodonea curve|flower) with {petals} petals"), "(rose curve|polar rose|rhodonea curve) with {petals} petals"])
        .examples(&[("Head[RoseCurvePlot[5]]", "Drawing"), ("plot a rose curve with 8 petals", "RoseCurvePlot[8]"), ("RoseCurvePlot[6]", "refused whole number k has 6 petals")]),
    Entry::run("RosePetalArea[petals: Integer, a: CurveSize = a] -> Any", "the area of one petal of a rose curve with so many petals", Exact, named::petal).cite("Half the integral of Cos[k t]^2 from -Pi/(2 k) to Pi/(2 k), worked out with SymPy 1.14")
        .ask(&["area of (one|a|each|a single) petal of (a|the|) (rose curve|rose|polar rose) with {petals} petals"]).cards(&[("Picture", "RoseCurvePlot[petals]")])
        .examples(&[("area of one petal of a rose with 8 petals", "Pi a^2/16"), ("RosePetalArea[3, 2]", "Pi/3"), ("RosePetalArea[5, 1]", "Pi/20"), ("RosePetalArea[6]", "refused whole number k has 6 petals")]),
    Entry::run("LissajousPlot[across: Integer, up: Integer, phase: HeadStart = 0] -> Drawing", "what a point draws that swings across and up at the same time, as on an oscilloscope", Machine, named::lissajous).cite("x = Sin[p t + d], y = Sin[q t]")
        .ask(&["[(plot|draw|sketch|show)] [(a|the)] (lissajous curve|lissajous figure|lissajous) [(with|for|of)] [(frequencies|ratio|the ratio)] {across} (and|to|by|:|,|) {up}", "[(plot|draw|sketch|show)] [(a|the)] (lissajous curve|lissajous figure|lissajous) [(with|for|of)] [(frequencies|ratio|the ratio)] {across} (and|to|by|:|,|) {up} [(and|with)] phase {phase}"])
        .examples(&[("draw a lissajous curve with frequencies 3 and 2", "LissajousPlot[3, 2, 0]"), ("Part[LissajousPlot[1, 1, Pi/2], 1, 1, 2, 1]", "{1., 0.}"), ("Part[LissajousPlot[1, 1, Quantity[90, \"deg\"]], 1, 1, 2, 1]", "{1., 0.}"), ("LissajousPlot[0, 2]", "refused whole number from 1 to 60")]),
    Entry::run("SpirographPlot[ring: Number, wheel: Number, pen: PenPlace = Automatic, Outside -> Truth = False] -> Drawing", "what a point of a circle draws that rolls in a ring or around it, as in a spirograph", Machine, named::spirograph).cite("The middle goes round in a circle and the wheel turns against it, without slipping")
        .ask(&["[(plot|draw|sketch|show)] (a|the|) (spirograph|hypotrochoid|hypocycloid) (with|) (ring|R =|r =|radii|big circle) {ring} [and] [(wheel|r =|small circle)] {wheel} [and] [(pen|d =|h =)] {pen}", "[(plot|draw|sketch|show)] (a|the|) (spirograph|hypotrochoid|hypocycloid) (with|) (ring|R =|r =|radii|big circle) {ring} [and] [(wheel|r =|small circle)] {wheel}"])
        .examples(&[("Head[SpirographPlot[5, 3, 5]]", "Drawing"), ("draw a hypocycloid with radii 4 and 1", "SpirographPlot[4, 1, Automatic, Outside -> False]"), ("Head[SpirographPlot[2, 1, Outside -> True]]", "Drawing"), ("SpirographPlot[2, 3]", "refused smaller than the ring")]),
    Entry::means("EpicycloidPlot[ring: Number = 5, wheel: Number = 1, pen: PenPlace = Automatic] -> Drawing", "what a point of a circle draws that rolls around the outside of another circle", "SpirographPlot[ring, wheel, pen, Outside -> True]").cite("The middle goes round in a circle and the wheel turns with it, without slipping")
        .ask(&[concat!(draw!(), " (an|the|) epicycloid with (radii|radius) {ring} and {wheel}"), concat!(draw!(), " (an|the|) epicycloid"), "epicycloid with (radii|radius) {ring} and {wheel}"])
        .examples(&[("draw an epicycloid with radii 4 and 1", "EpicycloidPlot[4, 1, Automatic]"), ("Part[EpicycloidPlot[4, 1], 1, 1, 2, 1]", "{4., 0.}"), ("EpicycloidPlot[4, 0]", "refused above 0")]),
    Entry::run("HelixLength[radius: Size, pitch: Size, turns: Number = 1] -> Any", "how long a screw line is, such as a spring or a spiral staircase, with the way up in one turn", Exact, named::helix).cite("Pythagoras, for one turn unrolled")
        .ask(&["length of (a|the|) helix with radius {radius} and pitch {pitch} and {turns} turns", "(length|arc length) of (a|the|) (helix|screw line|coil|spring|spiral staircase|coil spring|handrail) with radius {radius} [,] [and] pitch {pitch} [,] [and] {turns} turns", "(length|arc length) of (a|the|) (helix|screw line|coil) with radius {radius} [and] pitch {pitch}"]).cards(&[("Picture", "HelixPlot[radius, pitch, turns]")])
        .examples(&[("length of a helix with radius 3, pitch 2 and 5 turns", "5 Sqrt[36 Pi^2 + 4]"), ("HelixLength[3/(2 Pi), 4]", "5"), ("length of a spiral staircase with radius 1 m, pitch 3 m and 2 turns", "Quantity[2 Sqrt[4 Pi^2 + 9], \"m\"]"), ("HelixLength[Quantity[3/(2 Pi), \"m\"], Quantity[400, \"cm\"]]", "Quantity[5, \"m\"]")]),
    Entry::run("HelixPlot[radius: Size = 1, pitch: Size = 1, turns: Number = 3] -> Picture", "a screw line in space", Machine, named::helix_plot).cite("x = r Cos[t], y = r Sin[t], and up by the pitch in each turn")
        .ask(&[concat!(draw!(), " (a|the|) (helix|screw line)"), concat!(draw!(), " (a|the|) (helix|screw line) with radius {radius} [,] [and] pitch {pitch}")]).examples(&[("HelixPlot[2, 1, 3]", "ParametricPlot3D[{2 Cos[t], 2 Sin[t], 1 t/(2 Pi)}, {t, 0, 2 Pi 3}, PlotLabel -> \"a screw line\"]"), ("Part[HelixPlot[Quantity[1, \"cm\"], Quantity[5, \"mm\"], 1], 1, 3]", "t/(4 Pi)")]),

    // ---------- surfaces ----------
    Entry::run("NamedSurfacePlot[surface: NamedSurface] -> Picture", "the picture of a surface with a name, which can be turned", Machine, surfaces::plot).cite(MPMATH)
        .ask(&[concat!(draw!(), " (a|an|the|) {surface}"), "what does (a|an|the|) {surface} look like"]).cards(&[("Everything about it", "NamedSurfaceFacts[surface]")])
        .examples(&[("NamedSurfacePlot[\"paraboloid\"]", "ParametricPlot3D[{v Cos[u], v Sin[u], v^2}, {u, 0, 2 Pi}, {v, 0, 1.4}, PlotLabel -> \"paraboloid\"]"), ("plot a mobius strip", "NamedSurfacePlot[\"Möbius strip\"]")]),
    Entry::run("NamedSurfaceFacts[surface: NamedSurface] -> List", "equation and properties of a surface with a name", Exact, surfaces::facts).cite(MPMATH)
        .ask(&["(facts about|properties of|about|equation of|equation for|parametric equations of) (a|an|the|) {surface}"]).cards(&[("Picture", "NamedSurfacePlot[surface]")])
        .examples(&[("Part[NamedSurfaceFacts[\"catenoid\"], 3]", "\"equation\" -> x^2 + y^2 == Cosh[z]^2"), ("Part[NamedSurfaceFacts[\"Gabriel's horn\"], {4, 5}]", "{\"volume\" -> Pi, \"area\" -> Infinity}")]),
    Entry::run("NamedSurfaces[] -> List", "the surfaces that are known by name", Exact, surfaces::all).cite(MPMATH).ask(&["(list of|all|list the|names of) (named surfaces|famous surfaces|special surfaces)"]).examples(&[("NamedSurfaces[][[1]]", "\"Möbius strip\""), ("NamedSurfaces[][[-1]]", "\"seashell\"")]),

    Entry::means("GabrielsHornVolume[] -> Number", "how much fits into Gabriel's horn, whose surface has no end", "Pi").cite("The integral of Pi/x^2 from 1 to infinity, worked out with SymPy 1.14")
        .ask(&["volume of (gabriel's horn|gabriels horn|torricelli's trumpet|torricellis trumpet)"]).cards(&[("Everything about it", "NamedSurfaceFacts[\"Gabriel's horn\"]")]).examples(&[("volume of gabriel's horn", "Pi")]),

    // ---------- fractals ----------
    Entry::run("FractalPlot[fractal: Fractal, steps: FractalSteps = Automatic] -> Any", "the picture of a fractal after so many steps", Machine, fractals::plot).cite("The rule of each fractal, as its page says; the fern: https://en.wikipedia.org/wiki/Barnsley_fern, read on 2026-12-27")
        .ask(&[concat!(draw!(), " (a|an|the|) {fractal}"), concat!(draw!(), " (a|an|the|) {fractal} fractal"), "what does (a|an|the|) {fractal} look like", concat!(draw!(), " (a|an|the|) {fractal} ", "(after|with|of|at) {steps} (steps|iterations|levels|step|iteration)"), concat!(draw!(), " (a|an|the|) {fractal} ", "(after|at|of) (step|iteration|level|order|stage|depth) {steps}"), concat!("{fractal} ", "(after|with|of|at) {steps} (steps|iterations|levels|step|iteration)"), concat!("{fractal} ", "(after|at|of) (step|iteration|level|order|stage|depth) {steps}")])
        .cards(&[("Dimension", "FractalDimension[fractal]")])
        .examples(&[("draw a koch snowflake", "FractalPlot[\"Koch snowflake\", Automatic]"), ("Head[FractalPlot[\"dragon curve\"]]", "Drawing"), ("plot the sierpinski triangle after 3 steps", "FractalPlot[\"Sierpinski triangle\", 3]"), ("Head[FractalPlot[\"Barnsley fern\"]]", "Drawing"), ("Head[FractalPlot[\"Menger sponge\"]]", "Graphics3D"), ("FractalPlot[\"Koch snowflake\", 40]", "refused At most 7 steps")]),
    Entry::run("FractalFacts[fractal: Fractal] -> List", "dimension, length and area of a fractal with a name", Exact, fractals::facts).cite("Counted step by step; tested with SymPy 1.14")
        .ask(&["(facts about|properties of|about) (a|an|the|) {fractal}"]).cards(&[("Picture", "FractalPlot[fractal]")])
        .examples(&[("FractalFacts[\"Koch curve\"]", "{\"fractal\" -> \"Koch curve\", \"copies of itself\" -> 4, \"smaller by the factor\" -> 3, \"dimension\" -> Log[4]/Log[3], \"pieces after n steps\" -> 4^n, \"length after n steps\" -> a (4/3)^n}")]),
    Entry::run("FractalDimension[fractal: Fractal] -> Number", "the dimension of a fractal that consists of smaller copies of itself", Exact, fractals::dimension).cite("Log[copies]/Log[factor]; the values agree with https://en.wikipedia.org/wiki/List_of_fractals_by_Hausdorff_dimension, read on 2026-12-27")
        .ask(&["(dimension|fractal dimension|hausdorff dimension|similarity dimension) of (a|an|the|) {fractal}"]).cards(&[("Picture", "FractalPlot[fractal]")])
        .examples(&[("fractal dimension of the koch snowflake", "Log[4]/Log[3]"), ("FractalDimension[\"Menger sponge\"]", "Log[20]/Log[3]"), ("FractalDimension[\"Hilbert curve\"]", "2"), ("FractalDimension[\"Barnsley fern\"]", "refused does not exist")]),
    Entry::run("FractalAfter[fractal: Fractal, steps: FractalSteps = n, size: CurveSize = a] -> List", "how many parts a fractal has after so many steps, and how long, large or heavy it is", Exact, fractals::after).cite("Counted step by step; tested with SymPy 1.14")
        .ask(&[concat!("(size|perimeter|area|length|volume|sides|number of sides|number of triangles|surface) of (a|an|the|) {fractal} ", "(after|with|of|at) {steps} (steps|iterations|levels|step|iteration)"), concat!("(size|perimeter|area|length|volume|sides|number of sides|number of triangles|surface) of (a|an|the|) {fractal} ", "(after|at|of) (step|iteration|level|order|stage|depth) {steps}"), concat!("(size|perimeter|area|length|volume|sides|number of sides|number of triangles|surface) of (a|an|the|) {fractal} ", "(after|with|of|at) {steps} (steps|iterations|levels|step|iteration)", " [,] [(with|of|from)] [(a|)] (side|sides|edge|side length|size|sides of|side of) {size}"), concat!("(size|perimeter|area|length|volume|sides|number of sides|number of triangles|surface) of (a|an|the|) {fractal} ", "(after|at|of) (step|iteration|level|order|stage|depth) {steps}", " [,] [(with|of|from)] [(a|)] (side|sides|edge|side length|size|sides of|side of) {size}"), concat!("(size|perimeter|area|length|volume|sides|number of sides|number of triangles|surface) of (a|an|the|) {fractal} with (side|side length|size) {size} ", "(after|with|of|at) {steps} (steps|iterations|levels|step|iteration)"), concat!("(size|perimeter|area|length|volume|sides|number of sides|number of triangles|surface) of (a|an|the|) {fractal} with (side|side length|size) {size} ", "(after|at|of) (step|iteration|level|order|stage|depth) {steps}"), concat!("{fractal} (perimeter|area|length|volume|sides|number of sides|number of triangles|surface) ", "(after|with|of|at) {steps} (steps|iterations|levels|step|iteration)"), concat!("{fractal} (perimeter|area|length|volume|sides|number of sides|number of triangles|surface) ", "(after|at|of) (step|iteration|level|order|stage|depth) {steps}"), "(perimeter|area|length|volume) of (a|an|the|) {fractal}", concat!("how many (sides|pieces|triangles|squares|cubes) (does|has) (a|an|the|) {fractal} [(have|has)] ", "(after|with|of|at) {steps} (steps|iterations|levels|step|iteration)"), concat!("how many (sides|pieces|triangles|squares|cubes) (does|has) (a|an|the|) {fractal} [(have|has)] ", "(after|at|of) (step|iteration|level|order|stage|depth) {steps}")])
        .cards(&[("Picture", "FractalPlot[fractal, If[IntegerQ[steps] && steps < 5, steps, Automatic]]"), ("Dimension", "FractalDimension[fractal]")])
        .examples(&[("FractalAfter[\"Koch snowflake\", 3, 1]", "{\"sides\" -> 192, \"length of a side\" -> 1/27, \"perimeter\" -> 64/9, \"area\" -> 94 Sqrt[3]/243}"), ("volume of a menger sponge after 2 steps", "{\"cubes\" -> 400, \"volume\" -> 400 a^3/729, \"surface\" -> 1056 a^2/81}"), ("FractalAfter[\"Cantor set\", 4, 1]", "{\"pieces\" -> 16, \"length\" -> 16/81}")]),
    Entry::run("Fractals[] -> List", "the fractals that are known by name", Exact, fractals::all).cite("The rule of each fractal, as its page says").ask(&["(list of|all|list the|names of|famous) fractals"]).examples(&[("Fractals[][[1]]", "\"Koch snowflake\""), ("Fractals[][[-1]]", "\"Julia set\"")]),
    Entry::run("MandelbrotSetPlot[centre: ComplexNumber = -3/4, width: Number = 3, MaxIterations -> Any = Automatic] -> Drawing", "the Mandelbrot set around a place, so wide", Machine, escape::mandelbrot).cite("z -> z^2 + c from 0; whoever leaves the circle with the radius 2 never comes back")
        .ask(&[concat!(draw!(), " (the|a|) (mandelbrot set|mandelbrot|mandelbrot fractal|apple man)"), "what does (the|a|) (mandelbrot set|mandelbrot fractal) look like", "(mandelbrot set|mandelbrot fractal|the mandelbrot set|mandelbrot)", "(zoom|zoom in|zoom into) [(the|)] (mandelbrot set|mandelbrot) (at|around|to|near|on) {centre} [(with|and)] (width|wide) [(of|=)] {width}"])
        .cards(&[("Closer", "MandelbrotSetPlot[centre, width/4]")])
        .examples(&[("plot the mandelbrot set", "MandelbrotSetPlot[-3/4, 3]"), ("Head[MandelbrotSetPlot[-3/4 + I/10, 1/100]]", "Drawing"), ("MandelbrotSetPlot[0, 10^(-20)]", "refused cannot tell neighbouring dots apart")]),
    Entry::run("MandelbrotSetMemberQ[c: ComplexNumber] -> Truth", "does a number belong to the Mandelbrot set? Only what is certain is said", Exact, escape::member).cite("Fractions, the exact form of the two largest parts, and a bound for every rounding; tested with mpmath 1.3")
        .ask(&["is {c} (in|part of|inside|a member of|an element of) [the] (mandelbrot set|mandelbrot)", "does {c} (belong to|lie in) [the] (mandelbrot set|mandelbrot)"]).cards(&[("Picture around it", "MandelbrotSetPlot[c, 1/2]")])
        .examples(&[("is -1 in the mandelbrot set", "True"), ("is 1/2 in the mandelbrot set", "False"), ("MandelbrotSetMemberQ[I]", "True"), ("MandelbrotSetMemberQ[1/4 + 1/100]", "False"), ("MandelbrotSetMemberQ[-1/10 + 7/10 I]", "True"), ("MandelbrotSetMemberQ[-5/4 + 1/10 I]", "False"), ("MandelbrotSetMemberQ[-3/4 + 10^(-9) I]", "refused followed with certainty")]),
    Entry::run("JuliaSetPlot[c: ComplexNumber = -4/5 + 39 I/250, width: Number = 3.4, MaxIterations -> Any = Automatic] -> Drawing", "the Julia set of z^2 + c; the number c can be pulled", Machine, escape::julia).cite("z -> z^2 + c from every place of the picture")
        .ask(&[concat!(draw!(), " (the|a|) (julia set|julia fractal|julia) (for|of|with|at|where|) c = {c}"), concat!(draw!(), " (the|a|) (julia set|julia fractal|julia) (for|of|with|at) {c}"), "julia set (for|of|with|at|where|) c = {c}", "julia set (for|of|with|at) {c}", concat!(draw!(), " (the|a|) (julia set|julia fractal)"), "(julia set|julia fractal|the julia set|a julia set)"]).cards(&[("Is c in the Mandelbrot set?", "MandelbrotSetMemberQ[c]")])
        .examples(&[("Head[JuliaSetPlot[-4/5 + 156/1000 I]]", "Drawing"), ("julia set for c = -1", "JuliaSetPlot[-1, 3.4]"), ("draw a julia set", "JuliaSetPlot[-4/5 + 39 I/250, 3.4]")]),

    // ---------- tilings ----------
    Entry::run("TilingPlot[tiling: Tiling] -> Drawing", "the picture of a tiling of the plane with regular polygons, or of Penrose's", Machine, tilings::plot).cite(GRUNBAUM)
        .ask(&[concat!(draw!(), " (a|an|the|) {tiling} (tiling|tessellation|tesselation|tiles|pattern)"), "what does (a|an|the|) {tiling} (tiling|tessellation) look like", concat!(draw!(), " (a|the|) (tiling|tessellation|tesselation) (of|with|by|from) {tiling}"), "(tiling|tessellation|tesselation) (of|with|by|from) {tiling}", "{tiling} (tiling|tessellation)"])
        .examples(&[("draw a hexagon tiling", "TilingPlot[\"hexagons\"]"), ("Head[TilingPlot[\"Penrose\"]]", "Drawing"), ("TilingPlot[5]", "refused leave gaps"), ("Head[TilingPlot[\"snub square\"]]", "Drawing")]),
    Entry::run("RegularTilings[] -> List", "which regular polygons cover the plane alone", Exact, tilings::regular).cite(GRUNBAUM)
        .ask(&["(which|what) (regular polygons|regular shapes|shapes|polygons) [can] (tile|tessellate|cover|tessellate in) [the] [(plane|floor)]", "[(which|what are the|list the|all|how many)] regular (tilings|tessellations) [(are there|exist|of the plane)]"]).cards(&[("With several polygons", "UniformTilings[]")])
        .examples(&[("which regular polygons tile the plane", "{\"triangle\", \"square\", \"hexagon\"}")]),
    Entry::run("UniformTilings[] -> List", "the eleven tilings with regular polygons in which every corner looks the same, with the polygons around a corner", Exact, tilings::all).cite(GRUNBAUM)
        .ask(&["[(which|what are the|list the|all|how many)] (archimedean|semiregular|semi-regular|uniform) (tilings|tessellations) [(are there|exist|of the plane)]"]).examples(&[("Length[UniformTilings[]]", "11"), ("UniformTilings[][[4]]", "\"octagons and squares\" -> {4, 8, 8}")]),
    Entry::run("PolygonTilesQ[polygon: CornerCount] -> Truth", "do equal regular polygons with so many corners cover the plane without a gap?", Exact, tilings::covers).cite(GRUNBAUM)
        .ask(&["(can|do|does|will) {polygon} (tile|tessellate|cover) (the|a|) (plane|floor)", "(can|do|does|will) {polygon} (tile|tessellate)", "can (you|one|i|we) (tile|cover|tessellate|pave) (a|the|) (floor|plane|wall|bathroom floor|surface) with [(only|just)] {polygon}", "(tile|cover|tessellate|pave) (a|the|) (floor|plane|wall|bathroom floor|surface) with [(only|just)] {polygon}", "do {polygon} (tessellate|fit together|tile)"]).cards(&[("Picture", "TilingPlot[polygon]")]).examples(&[("can regular pentagons tile the plane", "False"), ("PolygonTilesQ[6]", "True"), ("PolygonTilesQ[12]", "False")]),
    Entry::means("CirclePackingDensity[] -> Number", "the largest part of the plane that equal circles can cover, each touching six others", "Pi/(2 Sqrt[3])").cite("https://en.wikipedia.org/wiki/Circle_packing, read on 2026-12-27")
        .ask(&["(circle packing density|packing density of circles|densest circle packing|density of circle packing|packing density for circles|densest packing of circles)"]).examples(&[("packing density of circles", "Pi/(2 Sqrt[3])")]),
    Entry::means("SpherePackingDensity[] -> Number", "the largest part of space that equal spheres can fill, as oranges in a pile", "Pi/(3 Sqrt[2])").cite("https://en.wikipedia.org/wiki/Sphere_packing, read on 2026-12-27")
        .ask(&["(sphere packing density|packing density of spheres|densest sphere packing|density of sphere packing|kepler conjecture density|packing density for spheres|densest packing of spheres)"]).examples(&[("packing density of spheres", "Pi/(3 Sqrt[2])")]),

    // ---------- knots ----------
    Entry::run("KnotPlot[knot: Knot] -> Drawing", "the picture of a knot as a closed braid", Machine, knots::plot).cite(KNOTS)
        .ask(&[concat!(draw!(), " (a|an|the|) {knot}"), "what does (a|an|the|) {knot} look like"]).cards(&[("Everything about it", "KnotFacts[knot]")]).examples(&[("draw a trefoil knot", "KnotPlot[\"trefoil\"]"), ("Head[KnotPlot[{-1, 2, -1, 2}]]", "Drawing"), ("KnotPlot[{1, 1}]", "refused links are not worked out")]),
    Entry::run("KnotFacts[knot: Knot] -> List", "crossings, braid, determinant and polynomials of a knot", Exact, knots::facts).cite(KNOTS)
        .ask(&["(facts about|properties of|invariants of|about) (a|an|the|) {knot}"]).cards(&[("Picture", "KnotPlot[knot]")])
        .examples(&[("KnotFacts[{1, 1, 1}]", "{\"braid\" -> {1, 1, 1}, \"determinant\" -> 3, \"Alexander polynomial\" -> t + 1/t - 1, \"Jones polynomial\" -> t + t^3 - t^4}"), ("Part[KnotFacts[\"trefoil\"], {2, 3, 4, 6}]", "{\"number in the tables\" -> \"3_1\", \"crossings at least\" -> 3, \"crossings to change until it opens\" -> 1, \"determinant\" -> 3}")]),
    Entry::run("KnotCrossings[knot: Knot] -> Integer", "how many crossings a knot has at least in any drawing", Exact, knots::crossings).cite(KNOTS)
        .ask(&["[the] crossings (of|in) (a|an|the|) {knot}", "(how many|number of|crossing number of) [crossings] (does|has|of|in|) (a|an|the|) {knot} [have]"]).cards(&[("Picture", "KnotPlot[knot]")]).examples(&[("how many crossings does a trefoil knot have", "3"), ("KnotCrossings[{1, 1, 1}]", "refused only for knots with a name")]),
    Entry::run("AlexanderPolynomial[knot: Knot] -> Any", "the Alexander polynomial of a knot, with value 1 at t = 1", Exact, knots::alexander_of).cite(KNOTS).ask(&["alexander polynomial (of|for) (a|an|the|) {knot}"]).cards(&[("Picture", "KnotPlot[knot]")])
        .examples(&[("alexander polynomial of the trefoil", "t + 1/t - 1"), ("AlexanderPolynomial[\"figure-eight knot\"]", "3 - t - 1/t"), ("AlexanderPolynomial[{1, 1, 1}]", "t + 1/t - 1")]),
    Entry::run("JonesPolynomial[knot: Knot] -> Any", "the Jones polynomial of a knot", Exact, knots::jones_of).cite(KNOTS).ask(&["jones polynomial (of|for) (a|an|the|) {knot}"]).cards(&[("Picture", "KnotPlot[knot]")])
        .examples(&[("jones polynomial of the figure eight knot", "t^2 - t + 1 - 1/t + 1/t^2"), ("JonesPolynomial[\"trefoil\"]", "1/t + 1/t^3 - 1/t^4")]),
    Entry::run("TricolorableQ[knot: Knot] -> Truth", "can the arcs of a knot be coloured with three colours so that at every crossing there is one or there are all three?", Exact, knots::coloured).cite(KNOTS)
        .ask(&["is (a|an|the|) {knot} (tricolorable|tricolourable|3-colorable|three-colorable)"]).examples(&[("is the trefoil tricolorable", "True"), ("TricolorableQ[\"figure-eight knot\"]", "False")]),
    Entry::run("Knots[] -> List", "the knots that are known by name, with their number in the tables", Exact, knots::all).cite(KNOTS).ask(&["(list of|list the|names of) [mathematical] knots"]).examples(&[("Knots[][[-1]]", "\"septafoil\" -> \"7_1\""), ("Knots[][[4]]", "\"figure-eight knot\" -> \"4_1\"")]),

    // ---------- special functions ----------
    Entry::run("BranchCuts[function: SpecialFunction] -> Text", "where the main value of a function of a complex number jumps", Exact, special::cuts).cite("The two values on both sides of each cut, with mpmath 1.3")
        .ask(&["(branch cut|branch cuts|branch cut discontinuities) (of|for) (the|a|an|) {function}", "where is the branch cut (of|for) (the|a|an|) {function}"]).examples(&[("branch cut of the logarithm", "\"from minus infinity to 0 on the real line\""), ("BranchCuts[\"Gamma\"]", "\"none\"")]),
    Entry::run("SpecialFunctionFacts[function: SpecialFunction] -> List", "what a function with a name is, and where it jumps", Exact, special::facts).cite("The formulas and the two values on both sides of each cut, with mpmath 1.3")
        .ask(&["(definition|formula) (of|for) (the|a|an|) {function}"]).examples(&[("Part[SpecialFunctionFacts[\"Gamma\"], 3]", "\"branch cut\" -> \"none\"")]),
    Entry::kind("BesselOrder", "the order of a Bessel function J, also as people write it: j0, J_1, order 5/2", special::is_order).read(|t| special::read_order(t, 'j')).said(|e| format!("J_{e}")).samples(&[("j0", "0"), ("order 2", "2")]),
    Entry::kind("BesselOrderY", "the order of a Bessel function Y: y0, Y_1", special::is_order).read(|t| special::read_order(t, 'y')).said(|e| format!("Y_{e}")).samples(&[("y0", "0"), ("y1", "1")]),
    Entry::run("BesselJZero[order: BesselOrder, k: NthOne = 1] -> Number", "the k-th place above 0 where the Bessel function J is zero", Machine, special::bessel_j).cite(MPMATH)
        .ask(&["{k} [positive] (zero|root) of [the] (bessel function|bessel|bessel function of the first kind|bessel functions) {order}", "(zero|root) [(number|no.)] {k} of [the] (bessel function|bessel|bessel function of the first kind|bessel functions) {order}", "(bessel|bessel function) {order} {k} [positive] (zero|root)", "[(all|the)] (zeros|zeroes|roots) of [the] (bessel function|bessel|bessel function of the first kind|bessel functions) {order}"])
        .examples(&[("BesselJZero[0, 1]", "2.4048255576957728"), ("BesselJZero[1, 2]", "7.015586669815619"), ("BesselJZero[5/2, 3]", "12.322940970566582"), ("BesselJZero[0, 0]", "refused needs which one")]),
    Entry::run("BesselYZero[order: BesselOrderY, k: NthOne = 1] -> Number", "the k-th place above 0 where the Bessel function Y is zero", Machine, special::bessel_y).cite(MPMATH).ask(&["{k} (zero|root) of [the] (bessel function|bessel|bessel function of the second kind|bessel functions) {order}", "(zero|root) [(number|no.)] {k} of [the] (bessel function|bessel|bessel function of the second kind|bessel functions) {order}", "(bessel|bessel function) {order} {k} (zero|root)", "[(all|the)] (zeros|zeroes|roots) of [the] (bessel function|bessel|bessel function of the second kind|bessel functions) {order}"]).examples(&[("BesselYZero[0, 1]", "0.8935769662791675"), ("BesselYZero[2, 3]", "10.023477979360038")]),
    Entry::run("AiryAiZero[k: NthOne = 1] -> Number", "the k-th place below 0 where the Airy function Ai is zero", Machine, special::airy).cite(MPMATH).ask(&["{k} (zero|root) of the (airy function|airy function ai|airy)", "{k} (zero|root) of (airy function|airy function ai|airy)", "(zero|zeros|root) {k} of [the] (airy function|airy) [ai]", "(airy function|airy) (zeros|zeroes|zero)", "(zeros|zeroes) of [the] (airy function|airy function ai|airy)"]).examples(&[("AiryAiZero[1]", "-2.338107410459767"), ("AiryAiZero[10]", "-12.828776752865757")]),
    Entry::run("ZetaZero[k: NthOne = 1] -> Number", "the k-th zero 1/2 + i t of the zeta function, counted upwards: the number t", Machine, special::zeta_zero).cite(MPMATH)
        .ask(&["{k} (zero|root) of the (zeta function|riemann zeta function)", "{k} (nontrivial|non-trivial) (zero|root) of [the] (zeta function|riemann zeta function|riemann zeta|zeta)"]).examples(&[("Abs[ZetaZero[1] - 14.134725141734693] < 10^(-11)", "True"), ("Abs[ZetaZero[100] - 236.52422966581621] < 10^(-10)", "True")]),
    Entry::run("SphericalBesselJ[n: Integer, x: Any] -> Any", "the spherical Bessel function of the first kind, which waves in a ball follow", Exact, special::spherical_j).cite(MPMATH).examples(&[("SphericalBesselJ[0, x]", "Sin[x]/x"), ("SphericalBesselJ[1, x] - (Sin[x]/x^2 - Cos[x]/x)", "0"), ("Abs[SphericalBesselJ[3, 0.5] - 0.001174035443867557] < 10^(-15)", "True"), ("SphericalBesselJ[2, 0]", "0")]),
    Entry::run("SphericalBesselY[n: Integer, x: Any] -> Any", "the spherical Bessel function of the second kind", Exact, special::spherical_y).cite(MPMATH).examples(&[("SphericalBesselY[0, x]", "-Cos[x]/x"), ("SphericalBesselY[2, 0]", "refused no value at 0")]),
    Entry::means("DawsonF[x: Formula] -> Any", "Dawson's integral, Exp[-x^2] times the integral of Exp[t^2] from 0 to x", "Sqrt[Pi]/2 Exp[-x^2] Erfi[x]").cite(MPMATH).ask(&["(dawson function|dawson integral|dawson's integral|dawson) (of|at) {x}"]).examples(&[("Abs[N[DawsonF[1]] - 0.53807950691276841914] < 10^(-15)", "True"), ("DawsonF[0]", "0")]),
    Entry::means("Gudermannian[x: Any] -> Any", "the angle that joins ordinary and hyperbolic functions: Sin of it is Tanh[x]", "2 ArcTan[Tanh[x/2]]").cite(MPMATH).examples(&[("Abs[N[Gudermannian[1]] - 0.86576948323965862429] < 10^(-15)", "True"), ("Gudermannian[0]", "0")]),
    Entry::means("InverseGudermannian[x: Any] -> Any", "the inverse of the Gudermannian: how far up a latitude stands on Mercator's map", "2 ArcTanh[Tan[x/2]]").cite(MPMATH).examples(&[("Abs[N[InverseGudermannian[1]] - 1.2261911708835170708] < 10^(-15)", "True")]),
    Entry::run("BernsteinBasis[n: Integer, k: Integer, x: Formula] -> Any", "a Bernstein polynomial, from which Bézier curves are made", Exact, special::bernstein).cite("Tested with SymPy 1.14").examples(&[("BernsteinBasis[3, 1, 1/2]", "3/8"), ("BernsteinBasis[1, 1, x]", "x"), ("BernsteinBasis[2, 0, 1/3] + BernsteinBasis[2, 1, 1/3] + BernsteinBasis[2, 2, 1/3]", "1"), ("BernsteinBasis[2, 1, x]", "2 x (1 - x)")]),
    Entry::run("ZernikeR[n: Integer, m: Integer, r: Any] -> Any", "the radial part of a Zernike polynomial, which describes the errors of lenses", Exact, special::zernike).cite("Tested with SymPy 1.14").examples(&[("ZernikeR[4, 0, r]", "6 r^4 - 6 r^2 + 1"), ("ZernikeR[3, 1, 1/2]", "-5/8"), ("ZernikeR[3, 2, r]", "0")]),
    Entry::run("SphericalHarmonicY[l: Integer, m: Integer, theta: Any = theta, phi: Any = phi] -> Any", "a spherical harmonic: the forms in which a ball swings, and the angles of an atom's orbitals", Exact, special::harmonic).cite("Tested with SymPy 1.14, function Ynm").ask(&["spherical harmonic with l = {l} and m = {m}", "spherical (harmonic|harmonics) [(with|for|of)] (l =|l|) {l} [(,|and)] (m =|m|) {m}"]).examples(&[("SphericalHarmonicY[0, 0, theta, phi]", "1/(2 Sqrt[Pi])"), ("SphericalHarmonicY[1, 0, 0, 0]", "Sqrt[3/Pi]/2"), ("spherical harmonic l=1 m=0", "Sqrt[3/Pi] Cos[theta]/2"), ("Abs[N[SphericalHarmonicY[3, 2, 1, 1/2]] - (0.21124997046489457 + 0.32900233583514675 I)] < 10^(-15)", "True")]),
    Entry::run("EllipticF[phi: Number, m: Number] -> Number", "the elliptic integral of the first kind up to an angle, with the parameter m = k^2", Machine, special::elliptic_f).cite(MPMATH).ask(&["(incomplete elliptic integral of the first kind|elliptic f) (of|at|with|for) {phi} [and] {m}"]).examples(&[("Abs[EllipticF[1, 1/2] - 1.0832167728451687] < 10^(-13)", "True"), ("Abs[EllipticF[Pi/2, 1/2] - N[EllipticK[1/2]]] < 10^(-13)", "True"), ("Abs[EllipticF[4, 1/2] - 4.619520616257107] < 10^(-13)", "True"), ("EllipticF[2, 2]", "refused no finite value")]),
    Entry::run("EllipticPi[n: Number, phi: Number, m: Any = Automatic] -> Number", "the elliptic integral of the third kind up to an angle; EllipticPi[n, m] with two numbers goes up to Pi/2", Machine, special::elliptic_pi).cite(MPMATH).examples(&[("Abs[EllipticPi[1/4, 1/2] - EllipticPi[1/4, Pi/2, 1/2]] < 10^(-13)", "True"), ("Abs[EllipticPi[1/4, 1, 1/2] - 1.171635421618677] < 10^(-13)", "True")]),
    Entry::run("JacobiSN[u: Number, m: Number] -> Number", "Jacobi's elliptic function sn, with the parameter m = k^2", Machine, special::sn).cite(MPMATH).examples(&[("JacobiSN[0, 1/2]", "0."), ("Abs[JacobiSN[5, 9/10] - 0.15498882055941760] < 10^(-13)", "True"), ("Abs[JacobiSN[1, 1/2] - 0.8030018248956439] < 10^(-13)", "True")]),
    Entry::run("JacobiCN[u: Number, m: Number] -> Number", "Jacobi's elliptic function cn, with the parameter m = k^2", Machine, special::cn).cite(MPMATH).examples(&[("JacobiCN[0, 1/2]", "1."), ("Abs[JacobiCN[1, 1/2] - 0.5959765676721407] < 10^(-13)", "True")]),
    Entry::run("JacobiDN[u: Number, m: Number] -> Number", "Jacobi's elliptic function dn, with the parameter m = k^2", Machine, special::dn).cite(MPMATH).examples(&[("JacobiDN[0, 1/2]", "1."), ("Abs[JacobiDN[1, 1/2] - 0.8231610016315963] < 10^(-13)", "True")]).laws(&["JacobiDN[0.7, m]^2 + m JacobiSN[0.7, m]^2 == 1"]),

    // ---------- not there yet ----------
    Entry::planned("MeijerG[a: Any, b: Any, x: Any] -> Any", "the function of Meijer, of which most others are special cases"),
    Entry::planned("MathieuC[a: Any, q: Any, x: Any] -> Any", "Mathieu's functions, for swings in an ellipse"),
    Entry::planned("HeunG[a: Any, q: Any, x: Any] -> Any", "Heun's function"),
    Entry::planned("StruveH[n: Any, x: Any] -> Any", "Struve's function"),
    Entry::planned("LerchPhi[z: Any, s: Any, a: Any] -> Any", "Lerch's function, a zeta function with a power in it"),
    Entry::planned("KnotFromDrawing[crossings: List] -> Knot", "a knot from the list of its crossings; a braid is read already"),
]);

fn is_size(e: &quod_expr::Expr) -> bool {
    let (n, u) = tool::size(e);
    quod_area::draw::num(&n).is_some_and(|x| x > 0.0) && (u.is_empty() || unit::unit(&u).is_some_and(|u| unit::unit("m").is_some_and(|m| m.dim == u.dim)))
}
fn is_start(e: &quod_expr::Expr) -> bool {
    match e.args_of("Quantity") {
        Some(_) => unit::of(e).is_some_and(|u| unit::unit("deg").is_some_and(|d| d.dim == u.dim)),
        None => !e.is_list() && e.as_str().is_none() && e.variables().is_empty() && !["True", "False", "Null"].iter().any(|w| e.is_sym(w)),
    }
}
/// A name alone. Some of these words mean the thing itself and not its curve.
fn alone(t: &str, find: fn(&str) -> Option<quod_expr::Expr>, call: &str) -> Option<quod_expr::Expr> {
    if matches!(&*tool::plain(t), "butterfly" | "heart" | "love heart" | "fern" | "snowflake" | "spiral" | "hanging chain" | "menger") { return None }
    find(t).map(|e| quod_expr::Expr::call(call, vec![e]))
}
fn first(e: &quod_expr::Expr) -> String {
    e.args().first().and_then(|r| r.args_of("Rule")).and_then(|r| r[1].as_str()).unwrap_or("").into()
}
