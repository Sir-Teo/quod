//! Formulas in which a plain number stands beside quantities: a friction coefficient, a magnification, an efficiency.
use quod_area::{Area, Entry};

pub const AREA: Area = Area::new("coefficients", "Numbers beside quantities", &[
    Entry::relation("SlidingForce[mu: Number, n: Force] -> Force", "the friction of a body that slides", "mu n").letters(&[("mu", "friction coefficient"), ("n", "normal force|pressing force")]).ask(&["sliding friction|sliding force"]).cite("Feynman Lectures I, 12")
        .examples(&[
            ("SlidingForce[3/10, Quantity[10, \"N\"]]", "Quantity[3, \"N\"]"),
            ("sliding friction with friction coefficient 0.3 and normal force 10 N", "Quantity[3, \"N\"]"),
            ("sliding friction for normal force 10 N and 0.3", "Quantity[3, \"N\"]"),
            ("friction coefficient when sliding friction is 3 N and normal force is 10 N", "3/10"),
            ("normal force when sliding friction is 3 N and friction coefficient is 0.3", "Quantity[10, \"N\"]"),
            ("SlidingForce[Quantity[3, \"N\"], Quantity[10, \"N\"]]", "refused needs a number"),
            ("SolveFor[\"SlidingForce\", {\"mu\" -> Quantity[3, \"N\"], \"n\" -> Quantity[10, \"N\"]}]", "refused has to be a number"),
            ("SlidingForce[3/10, 10]", "refused needs"),
        ]),
    // The result is the plain number
    Entry::relation("UsefulShare[out: Energy, in: Energy] -> Number", "what comes out as a part of what goes in", "out/in").letters(&[("out", "output"), ("in", "input")]).ask(&["useful share"]).cite("SI brochure, 9th edition")
        .examples(&[("useful share with output 3 J and input 4 J", "3/4"), ("input when useful share is 0.75 and output is 3 J", "Quantity[4, \"J\"]"), ("SolveFor[\"UsefulShare\", \"output\", {\"UsefulShare\" -> 3/4, \"input\" -> Quantity[4, \"kJ\"]}]", "Quantity[3000, \"J\"]")]),
    // Lengths and a plain number, with units and without
    Entry::system("ThinLens", "a thin lens", &[("f", "focal length", "Displacement"), ("a", "object distance", "Displacement"), ("b", "image distance", "Displacement"), ("m", "magnification", "Number")], &["1/f == 1/a + 1/b", "m == -b/a"])
        .ask(&["thin lens|lens"]).case(&[("f", "Quantity[10, \"cm\"]"), ("m", "-2")]).cite("Hecht, Optics, 5.2")
        .examples(&[
            ("SolveFor[\"ThinLens\", {\"magnification\" -> -2, \"focal length\" -> Quantity[10, \"cm\"]}]", "{\"object distance\" -> Quantity[15, \"cm\"], \"image distance\" -> Quantity[30, \"cm\"]}"),
            ("image distance of a lens with focal length 10 cm and magnification -2", "Quantity[30, \"cm\"]"),
            ("SolveFor[\"ThinLens\", {\"magnification\" -> -2, \"focal length\" -> 10}]", "{\"object distance\" -> 15, \"image distance\" -> 30}"),
            // A lens that spreads the light has a negative one, and a picture on the side of the thing
            ("image distance of a lens with focal length -10 cm and object distance 10 cm", "Quantity[-5, \"cm\"]"),
            ("magnification of a lens with object distance 15 cm and image distance 30 cm", "-2"),
            ("SolveFor[\"ThinLens\", {\"object distance\" -> Quantity[15, \"cm\"], \"image distance\" -> 30}]", "refused others have none"),
            ("SolveFor[\"ThinLens\", {\"magnification\" -> Quantity[30, \"deg\"], \"focal length\" -> 10}]", "refused has to be a number"),
        ]),
]);
