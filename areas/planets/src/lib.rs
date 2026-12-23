//! The planets. Shares the name Density with the elements; which one is meant follows from the argument.
#![forbid(unsafe_code)]
use quod_area::{Area, Entry};

pub const AREA: Area = Area::new("planets", "Planets", &[
    Entry::facts("Planet", "a planet|planets", include_str!("planets.tsv")).examples(&[
        ("radius of mars", "Quantity[33895/10, \"km\"]"),
        ("radius of mars in m", "Quantity[3389500, \"m\"]"),
        ("density of mercury", "Quantity[54289/10000, \"g/cm^3\"]"),
        ("which planet has the largest radius", "Entity[\"Planet\", \"Jupiter\"]"),
        ("planets with a radius below 5000 km", "{Entity[\"Planet\", \"Mercury\"], Entity[\"Planet\", \"Mars\"]}"),
        ("gravity of mars", "Quantity[371/100, \"m/s^2\"]"),
        ("distance from the sun of jupiter", "Quantity[778500000, \"km\"]"),
        ("mean temperature of venus", "Quantity[464, \"degC\"]"),
    ]),
]);
