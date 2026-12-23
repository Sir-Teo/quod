//! Circle, sphere, cone and triangle: whatever is given, everything that follows. No code.
#![forbid(unsafe_code)]
use quod_area::{Area, Entry};

pub const AREA: Area = Area::new("figures", "Geometric figures", &[
    Entry::system("Circle", "a circle", &[("r", "radius", "Length"), ("d", "diameter", "Length"), ("u", "circumference|perimeter", "Length"), ("s", "area", "Surface")],
        &["d == 2 r", "u == 2 Pi r", "s == Pi r^2"]).ask(&["circle"]).case(&[("r", "Quantity[2, \"m\"]")]).cite("Euclid, Elements XII.2; Archimedes, Measurement of a Circle")
        .examples(&[("area of a circle with radius 5", "25 Pi"), ("SolveFor[\"Circle\", \"radius\", {\"area\" -> Quantity[9 Pi, \"m^2\"]}]", "Quantity[3, \"m\"]"), ("SolveFor[\"Circle\", {\"diameter\" -> Quantity[4, \"cm\"]}]", "{\"radius\" -> Quantity[2, \"cm\"], \"circumference\" -> Quantity[4 Pi, \"cm\"], \"area\" -> Quantity[4 Pi, \"cm^2\"]}"), ("SolveFor[\"Circle\", \"area\", {\"radius\" -> -1}]", "refused below 0"), ("SolveFor[\"Circle\", \"area\", {\"radius\" -> 1, \"diameter\" -> 3}]", "refused contradict")]),
    Entry::system("Sphere", "a sphere", &[("r", "radius", "Length"), ("d", "diameter", "Length"), ("s", "surface|surface area|area", "Surface"), ("v", "volume", "Volume")],
        &["d == 2 r", "s == 4 Pi r^2", "v == 4/3 Pi r^3"]).ask(&["sphere|ball"]).case(&[("r", "Quantity[3, \"m\"]")]).cite("Archimedes, On the Sphere and Cylinder I")
        .examples(&[("volume of a sphere with r = 3", "36 Pi"), ("SolveFor[\"Sphere\", {\"radius\" -> 1}]", "{\"diameter\" -> 2, \"surface\" -> 4 Pi, \"volume\" -> 4 Pi/3}")]),
    Entry::system("Cone", "a cone", &[("r", "radius", "Length"), ("h", "height", "Length"), ("l", "slant height", "Length"), ("s", "surface|surface area|area", "Surface"), ("v", "volume", "Volume")],
        &["l^2 == r^2 + h^2", "s == Pi r (r + l)", "v == Pi r^2 h/3"]).ask(&["cone"]).case(&[("r", "3"), ("h", "4")]).taken("An upright cone; the surface includes the base.").cite("Euclid, Elements XII.10")
        .examples(&[("volume of a cone with radius 3 cm and height 4 cm", "Quantity[12 Pi, \"cm^3\"]"), ("SolveFor[\"Cone\", {\"r\" -> 3, \"h\" -> 4}]", "{\"slant height\" -> 5, \"surface\" -> 24 Pi, \"volume\" -> 12 Pi}")]),
    Entry::system("TriangleParts", "a triangle", &[("a", "side", "Length"), ("b", "side", "Length"), ("c", "side", "Length"), ("alpha", "angle", "Angle"), ("beta", "angle", "Angle"), ("gamma", "angle", "Angle"), ("u", "perimeter", "Length"), ("s", "area", "Surface")],
        &["a^2 == b^2 + c^2 - 2 b c Cos[alpha]", "b^2 == a^2 + c^2 - 2 a c Cos[beta]", "c^2 == a^2 + b^2 - 2 a b Cos[gamma]", "a Sin[beta] == b Sin[alpha]", "b Sin[gamma] == c Sin[beta]", "alpha + beta + gamma == Quantity[180, \"deg\"]", "u == a + b + c", "s == a b Sin[gamma]/2"])
        .valid(&["a < b + c", "b < a + c", "c < a + b", "alpha > 0", "beta > 0", "gamma > 0"]).ask(&["triangle"]).case(&[("a", "3"), ("b", "4"), ("c", "5")]).taken("The angle alpha lies opposite the side a, beta opposite b, gamma opposite c.").cite("Euclid, Elements II.12 and II.13")
        .examples(&[
            ("SolveFor[\"TriangleParts\", \"gamma\", {\"a\" -> 3, \"b\" -> 4, \"c\" -> 5}]", "Quantity[90, \"deg\"]"),
            ("SolveFor[\"TriangleParts\", {\"a\" -> 1, \"b\" -> 1, \"c\" -> 1}]", "{\"angle alpha\" -> Quantity[60, \"deg\"], \"angle beta\" -> Quantity[60, \"deg\"], \"angle gamma\" -> Quantity[60, \"deg\"], \"perimeter\" -> 3, \"area\" -> Sqrt[3]/4}"),
            ("perimeter of a triangle with sides 3 cm, 4 cm and 5 cm", "Quantity[12, \"cm\"]"),
            ("SolveFor[\"TriangleParts\", \"area\", {\"a\" -> 1, \"b\" -> 2, \"c\" -> 4}]", "refused fits"),
            // Two triangles have these parts, so there is no one answer
            ("SolveFor[\"TriangleParts\", \"c\", {\"a\" -> 3, \"b\" -> 4, \"alpha\" -> Quantity[30, \"deg\"]}]", "refused more than one answer"),
        ]),
]);
