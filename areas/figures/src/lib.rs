//! Plane figures and solids: whatever is given, everything that follows. A figure is its letters and the equations between
//! them, so there is code only for the pictures.
#![forbid(unsafe_code)]
use quod_area::{Area, Basis, Entry};
mod plot;

pub const AREA: Area = Area::new("figures", "Geometric figures", &[
    // ---------- around a circle ----------
    Entry::system("Circle", "a circle", &[("r", "radius", "Length"), ("d", "diameter", "Length"), ("u", "circumference|perimeter", "Length"), ("s", "area|surface area", "Surface")],
        &["d == 2 r", "u == 2 Pi r", "s == Pi r^2"]).ask(&["circle|disk|disc"]).case(&[("r", "Quantity[2, \"m\"]")]).cite("Euclid, Elements XII.2; Archimedes, Measurement of a Circle").cards(&[("Picture", "CirclePlot[r]")])
        .examples(&[("area of a circle with radius 5", "25 Pi"), ("SolveFor[\"Circle\", \"radius\", {\"area\" -> Quantity[9 Pi, \"m^2\"]}]", "Quantity[3, \"m\"]"), ("SolveFor[\"Circle\", {\"diameter\" -> Quantity[4, \"cm\"]}]", "{\"radius\" -> Quantity[2, \"cm\"], \"circumference\" -> Quantity[4 Pi, \"cm\"], \"area\" -> Quantity[4 Pi, \"cm^2\"]}"), ("SolveFor[\"Circle\", \"area\", {\"radius\" -> -1}]", "refused below 0"), ("SolveFor[\"Circle\", \"area\", {\"radius\" -> 1, \"diameter\" -> 3}]", "refused contradict")]),
    Entry::system("Semicircle", "a semicircle", &[("r", "radius", "Length"), ("d", "diameter", "Length"), ("u", "perimeter", "Length"), ("s", "area", "Surface")],
        &["d == 2 r", "u == Pi r + 2 r", "s == Pi r^2/2"]).ask(&["semicircle|semi-circle|half circle"]).case(&[("r", "3")]).taken("The perimeter includes the straight side.").cite("Euclid, Elements XII.2")
        .examples(&[("perimeter of a semicircle with radius 2", "2 Pi + 4")]),
    Entry::system("Sector", "a sector of a circle", &[("r", "radius", "Length"), ("t", "central angle|angle|theta", "Angle"), ("b", "arc length|length|arc", "Length"), ("c", "chord|chord length", "Length"), ("u", "perimeter", "Length"), ("s", "area", "Surface")],
        &["b == r t", "s == r^2 t/2", "u == 2 r + r t", "c == 2 r Sin[t/2]"]).ask(&["sector|sector of a circle|circular sector|circle sector|arc|arc of a circle|circular arc"]).case(&[("r", "6"), ("t", "Quantity[60, \"deg\"]")]).valid(&["t > 0", "t <= Quantity[360, \"deg\"]"]).cite("Euclid, Elements VI.33")
        .examples(&[("area of a sector with radius 6 and angle 60 degrees", "6 Pi"), ("arc length of radius 10 and angle 90 degrees", "5 Pi")]),
    Entry::system("Annulus", "a ring between two circles", &[("a", "outer radius|larger radius|radius|radii", "Length"), ("b", "inner radius|smaller radius|radius|radii", "Length"), ("u", "perimeter", "Length"), ("s", "area", "Surface")],
        &["s == Pi (a^2 - b^2)", "u == 2 Pi (a + b)"]).ask(&["annulus|ring"]).case(&[("a", "5"), ("b", "3")]).valid(&["b < a"]).taken("The perimeter is that of both circles together.").cite("Euclid, Elements XII.2")
        .examples(&[("area of a ring with outer radius 5 and inner radius 3", "16 Pi")]),
    Entry::system("Ellipse", "an ellipse", &[("a", "semi-major axis|semimajor axis|semi-axis|semi-axes|semiaxes|semi axes", "Length"), ("b", "semi-minor axis|semiminor axis|semi-axis|semi-axes|semiaxes|semi axes", "Length"), ("m", "major axis|axis|axes", "Length"), ("n", "minor axis|axis|axes", "Length"), ("s", "area", "Surface")],
        &["m == 2 a", "n == 2 b", "s == Pi a b"]).ask(&["ellipse"]).case(&[("a", "5"), ("b", "3")]).valid(&["b <= a"]).cite("Archimedes, On Conoids and Spheroids 5")
        .examples(&[("area of an ellipse with semi-axes 3 cm and 2 cm", "Quantity[6 Pi, \"cm^2\"]")]),
    // ---------- with corners ----------
    Entry::system("Square", "a square", &[("a", "side|side length|length", "Length"), ("d", "diagonal", "Length"), ("u", "perimeter", "Length"), ("s", "area", "Surface")],
        &["d == Sqrt[2] a", "u == 4 a", "s == a^2"]).ask(&["square"]).case(&[("a", "3")]).cite("Euclid, Elements I.47").cards(&[("Picture", "RectanglePlot[a, a]")])
        .examples(&[("diagonal of a square with side 4", "4 Sqrt[2]"), ("side of a square with area 49", "7")]),
    Entry::system("Rectangle", "a rectangle", &[("a", "length|side", "Length"), ("b", "width|breadth|height|side", "Length"), ("d", "diagonal", "Length"), ("u", "perimeter", "Length"), ("s", "area", "Surface")],
        &["d^2 == a^2 + b^2", "u == 2 (a + b)", "s == a b"]).ask(&["rectangle|rectangular field|rectangular room"]).case(&[("a", "3"), ("b", "4")]).cite("Euclid, Elements I.47").cards(&[("Picture", "RectanglePlot[a, b]")])
        .examples(&[("area of a rectangle 5 by 8", "40"), ("perimeter of a rectangle with length 3 m and width 50 cm", "Quantity[7, \"m\"]")]),
    Entry::system("EquilateralTriangle", "an equilateral triangle", &[("a", "side|side length", "Length"), ("h", "height|altitude", "Length"), ("u", "perimeter", "Length"), ("s", "area", "Surface")],
        &["h == Sqrt[3]/2 a", "u == 3 a", "s == Sqrt[3]/4 a^2"]).ask(&["equilateral triangle"]).case(&[("a", "2")]).cite("Euclid, Elements I.1 and I.47")
        .examples(&[("area of an equilateral triangle with side 4", "4 Sqrt[3]")]),
    Entry::system("RightTriangle", "a right triangle", &[("a", "shorter leg|one leg|leg|base|side", "Length"), ("b", "longer leg|other leg|height|leg|side", "Length"), ("c", "hypotenuse", "Length"), ("u", "perimeter", "Length"), ("s", "area", "Surface")],
        &["c^2 == a^2 + b^2", "u == a + b + c", "s == a b/2"]).ask(&["right triangle|right-angled triangle|right angled triangle|right angle triangle"]).case(&[("a", "3"), ("b", "4")]).cite("Euclid, Elements I.47")
        .examples(&[("hypotenuse of a right triangle with legs 5 and 12", "13")]),
    Entry::system("Parallelogram", "a parallelogram", &[("a", "base", "Length"), ("h", "height|altitude", "Length"), ("b", "side", "Length"), ("u", "perimeter", "Length"), ("s", "area", "Surface")],
        &["s == a h", "u == 2 (a + b)"]).ask(&["parallelogram"]).case(&[("a", "6"), ("h", "3"), ("b", "5")]).valid(&["h <= b"]).taken("The height stands on the base.").cite("Euclid, Elements I.35")
        .examples(&[("area of a parallelogram with base 6 and height 3", "18")]),
    Entry::system("Trapezoid", "a trapezoid", &[("a", "bottom|parallel side|base", "Length"), ("b", "top|parallel side|base", "Length"), ("h", "height|altitude", "Length"), ("m", "midline", "Length"), ("s", "area", "Surface")],
        &["m == (a + b)/2", "s == m h"]).ask(&["trapezoid|trapezium"]).case(&[("a", "3"), ("b", "5"), ("h", "4")]).cite("Euclid, Elements I.41")
        .examples(&[("area of a trapezoid with bases 3 and 5 and height 4", "16")]),
    Entry::system("Rhombus", "a rhombus", &[("p", "longer diagonal|diagonal", "Length"), ("q", "shorter diagonal|other diagonal|diagonal", "Length"), ("a", "side|side length", "Length"), ("u", "perimeter", "Length"), ("s", "area", "Surface")],
        &["4 a^2 == p^2 + q^2", "u == 4 a", "s == p q/2"]).ask(&["rhombus"]).case(&[("p", "8"), ("q", "6")]).cite("Euclid, Elements I.34 and I.47")
        .examples(&[("area of a rhombus with diagonals 6 and 8", "24")]),
    Entry::system("Kite", "a kite", &[("p", "diagonal", "Length"), ("q", "other diagonal|diagonal", "Length"), ("s", "area", "Surface")],
        &["s == p q/2"]).ask(&["kite"]).case(&[("p", "6"), ("q", "8")]).cite("Euclid, Elements I.41")
        .examples(&[("area of a kite with diagonals 6 and 8", "24")]),
    // ---------- solids ----------
    Entry::system("Cube", "a cube", &[("a", "edge|edge length|side|side length", "Length"), ("d", "space diagonal|diagonal", "Length"), ("s", "surface|total surface area|surface area|area", "Surface"), ("v", "volume", "Volume")],
        &["d == Sqrt[3] a", "s == 6 a^2", "v == a^3"]).ask(&["cube"]).case(&[("a", "3")]).cite("Euclid, Elements XI.33")
        .examples(&[("volume of a cube with side 5", "125")]),
    Entry::system("Cuboid", "a box", &[("a", "length|side|edge|dimension", "Length"), ("b", "width|breadth|depth|side|edge|dimension", "Length"), ("c", "height|side|edge|dimension", "Length"), ("d", "space diagonal|diagonal", "Length"), ("s", "surface|total surface area|surface area|area", "Surface"), ("v", "volume", "Volume")],
        &["d^2 == a^2 + b^2 + c^2", "s == 2 (a b + a c + b c)", "v == a b c"]).ask(&["box|cuboid|rectangular prism|rectangular box|rectangular solid"]).case(&[("a", "2"), ("b", "3"), ("c", "4")]).cite("Euclid, Elements XI.32")
        .examples(&[("volume of a box 2 by 3 by 4", "24"), ("surface area of a box 2 by 3 by 4", "52")]),
    Entry::system("Sphere", "a sphere", &[("r", "radius", "Length"), ("d", "diameter", "Length"), ("s", "surface|surface area|area", "Surface"), ("v", "volume", "Volume")],
        &["d == 2 r", "s == 4 Pi r^2", "v == 4/3 Pi r^3"]).ask(&["sphere|ball"]).case(&[("r", "Quantity[3, \"m\"]")]).cite("Archimedes, On the Sphere and Cylinder I")
        .examples(&[("volume of a sphere with r = 3", "36 Pi"), ("SolveFor[\"Sphere\", {\"radius\" -> 1}]", "{\"diameter\" -> 2, \"surface\" -> 4 Pi, \"volume\" -> 4 Pi/3}")]),
    Entry::system("Hemisphere", "a hemisphere", &[("r", "radius", "Length"), ("d", "diameter", "Length"), ("m", "curved surface|curved surface area", "Surface"), ("s", "surface|total surface area|surface area", "Surface"), ("v", "volume", "Volume")],
        &["d == 2 r", "m == 2 Pi r^2", "s == 3 Pi r^2", "v == 2/3 Pi r^3"]).ask(&["hemisphere"]).case(&[("r", "3")]).taken("The surface includes the flat side.").cite("Archimedes, On the Sphere and Cylinder I")
        .examples(&[("volume of a hemisphere with radius 3", "18 Pi")]),
    Entry::system("Cylinder", "a cylinder", &[("r", "radius", "Length"), ("d", "diameter", "Length"), ("h", "height|length", "Length"), ("m", "curved surface|curved surface area|lateral surface area|lateral area", "Surface"), ("s", "surface|total surface area|surface area", "Surface"), ("v", "volume", "Volume")],
        &["d == 2 r", "m == 2 Pi r h", "s == 2 Pi r (r + h)", "v == Pi r^2 h"]).ask(&["cylinder"]).case(&[("r", "2"), ("h", "5")]).taken("An upright cylinder; the surface includes both ends.").cite("Euclid, Elements XII.11 and XII.14")
        .examples(&[("volume of a cylinder with radius 2 and height 5", "20 Pi")]),
    Entry::system("Cone", "a cone", &[("r", "radius", "Length"), ("d", "diameter", "Length"), ("h", "height", "Length"), ("l", "slant height|slant", "Length"), ("m", "curved surface|curved surface area|lateral surface area|lateral area", "Surface"), ("s", "surface|total surface area|surface area|area", "Surface"), ("v", "volume", "Volume")],
        &["d == 2 r", "l^2 == r^2 + h^2", "m == Pi r l", "s == Pi r (r + l)", "v == Pi r^2 h/3"]).ask(&["cone"]).case(&[("r", "3"), ("h", "4")]).taken("An upright cone; the surface includes the base.").cite("Euclid, Elements XII.10")
        .examples(&[("volume of a cone with radius 3 cm and height 4 cm", "Quantity[12 Pi, \"cm^3\"]"), ("SolveFor[\"Cone\", {\"r\" -> 3, \"h\" -> 4}]", "{\"diameter\" -> 6, \"slant height\" -> 5, \"curved surface\" -> 15 Pi, \"surface\" -> 24 Pi, \"volume\" -> 12 Pi}")]),
    Entry::system("Frustum", "a cone with its top cut off", &[("a", "larger radius|bottom radius|radius|radii", "Length"), ("b", "smaller radius|top radius|radius|radii", "Length"), ("h", "height", "Length"), ("v", "volume", "Volume")],
        &["v == Pi h (a^2 + a b + b^2)/3"]).ask(&["frustum|truncated cone"]).case(&[("a", "3"), ("b", "1"), ("h", "2")]).cite("Heron, Metrica II")
        .examples(&[("volume of a frustum with radii 3 and 1 and height 2", "26 Pi/3")]),
    Entry::system("SquarePyramid", "a pyramid with a square base", &[("a", "base side|base length|base edge|side|side length|base", "Length"), ("h", "height", "Length"), ("l", "slant height|slant", "Length"), ("s", "surface|total surface area|surface area", "Surface"), ("v", "volume", "Volume")],
        &["l^2 == h^2 + a^2/4", "s == a^2 + 2 a l", "v == a^2 h/3"]).ask(&["square pyramid|square-based pyramid|pyramid with a square base"]).case(&[("a", "6"), ("h", "4")]).taken("The top stands above the middle of the base; the surface includes the base.").cite("Euclid, Elements XII.7")
        .examples(&[("surface area of a square pyramid with base side 6 and height 4", "96")]),
    Entry::system("Pyramid", "a pyramid", &[("g", "base area|area of the base", "Surface"), ("h", "height", "Length"), ("v", "volume", "Volume")],
        &["v == g h/3"]).ask(&["pyramid"]).case(&[("g", "12"), ("h", "5")]).cite("Euclid, Elements XII.7")
        .examples(&[("volume of a pyramid with base area 12 and height 5", "20")]),
    Entry::system("Prism", "a prism", &[("g", "base area|area of the base|cross section", "Surface"), ("h", "height|length", "Length"), ("v", "volume", "Volume")],
        &["v == g h"]).ask(&["prism|triangular prism"]).case(&[("g", "6"), ("h", "5")]).cite("Euclid, Elements XI.39")
        .examples(&[("volume of a prism with base area 6 cm^2 and height 5 cm", "Quantity[30, \"cm^3\"]")]),
    Entry::system("Tetrahedron", "a regular tetrahedron", &[("a", "edge|edge length|side|side length", "Length"), ("h", "height", "Length"), ("s", "surface|surface area", "Surface"), ("v", "volume", "Volume")],
        &["h == Sqrt[2/3] a", "s == Sqrt[3] a^2", "v == a^3/(6 Sqrt[2])"]).ask(&["tetrahedron|regular tetrahedron"]).case(&[("a", "6")]).cite("Euclid, Elements XIII.13")
        .examples(&[("volume of a regular tetrahedron with edge 6", "18 Sqrt[2]")]),
    Entry::system("Octahedron", "a regular octahedron", &[("a", "edge|edge length|side|side length", "Length"), ("s", "surface|surface area", "Surface"), ("v", "volume", "Volume")],
        &["s == 2 Sqrt[3] a^2", "v == Sqrt[2]/3 a^3"]).ask(&["octahedron|regular octahedron"]).case(&[("a", "3")]).cite("Euclid, Elements XIII.14")
        .examples(&[("volume of a regular octahedron with edge 3", "9 Sqrt[2]")]),
    Entry::system("Torus", "a torus", &[("a", "major radius|radius|radii", "Length"), ("b", "minor radius|radius|radii", "Length"), ("s", "surface|surface area", "Surface"), ("v", "volume", "Volume")],
        &["s == 4 Pi^2 a b", "v == 2 Pi^2 a b^2"]).ask(&["torus|donut|doughnut"]).case(&[("a", "5"), ("b", "2")]).valid(&["b <= a"]).taken("The major radius goes from the middle of the hole to the middle of the tube.").cite("Pappus, Collection VII")
        .examples(&[("volume of a torus with major radius 5 and minor radius 2", "40 Pi^2")]),
    Entry::system("TriangleParts", "a triangle", &[("a", "side", "Length"), ("b", "side", "Length"), ("c", "side", "Length"), ("alpha", "angle", "Angle"), ("beta", "angle", "Angle"), ("gamma", "angle", "Angle"), ("u", "perimeter", "Length"), ("s", "area", "Surface")],
        &["a^2 == b^2 + c^2 - 2 b c Cos[alpha]", "b^2 == a^2 + c^2 - 2 a c Cos[beta]", "c^2 == a^2 + b^2 - 2 a b Cos[gamma]", "a Sin[beta] == b Sin[alpha]", "b Sin[gamma] == c Sin[beta]", "alpha + beta + gamma == Quantity[180, \"deg\"]", "u == a + b + c", "s == a b Sin[gamma]/2"])
        .valid(&["a < b + c", "b < a + c", "c < a + b", "alpha > 0", "beta > 0", "gamma > 0"]).ask(&["triangle"]).case(&[("a", "3"), ("b", "4"), ("c", "5")]).taken("The angle alpha lies opposite the side a, beta opposite b, gamma opposite c.").cite("Euclid, Elements II.12 and II.13")
        .cards(&[("Picture", "TrianglePlot[a, b, c]")])
        .examples(&[
            ("SolveFor[\"TriangleParts\", \"gamma\", {\"a\" -> 3, \"b\" -> 4, \"c\" -> 5}]", "Quantity[90, \"deg\"]"),
            ("SolveFor[\"TriangleParts\", {\"a\" -> 1, \"b\" -> 1, \"c\" -> 1}]", "{\"angle alpha\" -> Quantity[60, \"deg\"], \"angle beta\" -> Quantity[60, \"deg\"], \"angle gamma\" -> Quantity[60, \"deg\"], \"perimeter\" -> 3, \"area\" -> Sqrt[3]/4}"),
            ("perimeter of a triangle with sides 3 cm, 4 cm and 5 cm", "Quantity[12, \"cm\"]"),
            ("SolveFor[\"TriangleParts\", \"area\", {\"a\" -> 1, \"b\" -> 2, \"c\" -> 4}]", "refused fits"),
            // Two triangles have these parts, so there is no one answer
            ("SolveFor[\"TriangleParts\", \"c\", {\"a\" -> 3, \"b\" -> 4, \"alpha\" -> Quantity[30, \"deg\"]}]", "refused more than one answer"),
        ]),
    // ---------- pictures. A handle that is pulled gives the figure with its new measures. Frame is how far the picture reaches; 0 leaves that to the picture ----------
    Entry::run("CirclePlot[radius: Size, Frame -> Number = 0] -> Drawing", "a circle with this radius", Basis::Machine, plot::circle).ask(&["draw a circle with radius {radius}"])
        .examples(&[("Part[CirclePlot[3], 3, 1, 3]", "Function[v, {\"#\" -> v, \"Frame\" -> 5, \"about\" -> Hold[SolveFor[\"Circle\", {\"r\" -> v}]]}]"), ("CirclePlot[Quantity[-1, \"m\"]]", "refused above 0")]),
    Entry::run("RectanglePlot[length: Size, width: Size, Frame -> Number = 0] -> Drawing", "a rectangle with these sides", Basis::Machine, plot::rectangle).ask(&["draw a rectangle {length} by {width}"])
        .examples(&[("Part[RectanglePlot[3, 4], 3, 1, 1]", "{3., 4.}"), ("RectanglePlot[3, 0]", "refused above 0")]),
    Entry::run("TrianglePlot[a: Size, b: Size, c: Size, Frame -> Number = 0] -> Drawing", "a triangle with these sides", Basis::Machine, plot::triangle).ask(&["draw a triangle with sides {a}, {b} and {c}"])
        .examples(&[("Part[TrianglePlot[3, 4, 5], 3, 1, 1]", "{3.2, 2.4}"), ("TrianglePlot[1, 2, 4]", "refused longer together")]),
]);
