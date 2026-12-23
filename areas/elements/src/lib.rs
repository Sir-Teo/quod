//! The chemical elements. No code: the columns of the file become functions, phrases, cards and help.
#![forbid(unsafe_code)]
use quod_area::{Area, Entry};

pub const AREA: Area = Area::new("elements", "Chemical elements", &[
    Entry::facts("ChemicalElement", "a chemical element|chemical elements", include_str!("elements.tsv")).examples(&[
        ("atomic number of iron", "26"),
        ("AtomicMass[Entity[\"ChemicalElement\", \"iron\"]]", "Quantity[55845/1000, \"g/mol\"]"),
        ("square root of the atomic number of iron", "Sqrt[26]"),
        ("atomic number of iron, copper and gold", "{26, 29, 79}"),
        ("chemical element with the largest density", "Entity[\"ChemicalElement\", \"osmium\"]"),
        ("boiling point of iron", "Quantity[313415/100, \"K\"]"),
        ("electronegativity of fluorine", "398/100"),
    ]),
]);
