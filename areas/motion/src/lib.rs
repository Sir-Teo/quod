//! Mechanics from formulas, without code. Each formula answers for every one of its letters, forwards and backwards.
#![forbid(unsafe_code)]
use quod_area::{Area, Entry};

pub const AREA: Area = Area::new("motion", "Motion and energy", &[
    Entry::relation("KineticEnergy[m: Mass, v: Speed] -> Energy", "the energy of a body that moves", "m v^2/2").ask(&["kinetic energy"]).taken("By Newton, which is right for speeds far below that of light.").valid(&["v < Quantity[299792458, \"m/s\"]"]).cite("Feynman Lectures I, 4").examples(&[
        ("KineticEnergy[Quantity[2, \"kg\"], Quantity[36, \"km/h\"]]", "Quantity[100, \"J\"]"),
        ("kinetic energy of a 2 kg ball at 3 m/s", "Quantity[9, \"J\"]"),
        ("speed of a 2 kg ball with kinetic energy 9 J", "Quantity[3, \"m/s\"]"),
        ("KineticEnergy[Quantity[1, \"kg\"], Quantity[400000, \"km/s\"]]", "refused holds only where"),
        ("SolveFor[\"KineticEnergy\", \"v\", {\"m\" -> Quantity[2, \"kg\"], \"KineticEnergy\" -> Quantity[-9, \"J\"]}]", "refused fits these values"),
    ]),
    Entry::relation("LinearMomentum[m: Mass, v: Speed] -> Momentum", "mass times velocity", "m v").ask(&["momentum"]).valid(&["v < Quantity[299792458, \"m/s\"]"]).cite("Feynman Lectures I, 9").examples(&[("mass when momentum is 6 kg*m/s and speed is 3 m/s", "Quantity[2, \"kg\"]"), ("LinearMomentum[Quantity[2, \"kg\"], Quantity[3, \"m/s\"]]", "Quantity[6, \"kg*m/s\"]")]),
    Entry::relation("LiftingEnergy[m: Mass, h: Length] -> Energy", "the energy gained by lifting a body", "m h Quantity[980665/100000, \"m/s^2\"]").letters(&[("h", "height|altitude")]).ask(&["potential energy"]).taken("Standard gravity, 9.80665 m/s\u{b2}.").cite("Feynman Lectures I, 4")
        .examples(&[("potential energy of 2 kg at height 10 m", "Quantity[196133/1000, \"J\"]")]),
]);
