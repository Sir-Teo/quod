//! What a few materials are like. The figures are rounded textbook values: real alloys, woods and stones differ by a tenth and
//! more. 0 stands for "no figure here", never for nothing.
use quod_area::fold;

/// All read on 2026-12-25 in works of the United States and in one free data set:
/// USGS Bulletin 2131 (Robie and Hemingway 1995): specific heats at 25 degrees of elements, gases and ammonia, and what it takes
/// to melt and boil them. NBS Monograph 29 (1961): expansion at 20 degrees; for pyrex and quartz the mean from 0 to 27. NIST
/// cryogenic material properties, fits at 20 degrees: copper, aluminium 1100, lead, stainless steel, and invar as the mean from -23 to 20. NIST
/// Technical Note 1681, equation 5.6a at 20 degrees: steel. CRREL Report 81-10 (Yen 1981): ice, its specific heat at -5
/// degrees, and snow of 200 kg/m^3. NBS Research Paper 1228 (1939): water at 100 degrees. NBS Circular 564 (1955): air at 20
/// degrees and steam at 127. USGS Open-File Report 88-441, table 15: water at 30 degrees. Jones and Harris, J. Res. NIST 97 (1992):
/// what water swells. USBR report DSO-2015-02: expansion of concrete. US Coast Guard CHRIS manual (1999): ethanol, glycerin,
/// benzene, petrol, what boils mercury and ammonia away, and densities; what a volume gains follows from its densities near 20 degrees.
/// EnergyPlus, its data sets of materials (BSD licence): glass, concrete, brick, stone, wood, boards and glass wool.
/// Water: the calorie of 15 degrees, 4.1858 J, from NIST SP 811. Air: 7/2 of the gas constant by its molar mass, and its growth is
/// one by the temperature, at 20 degrees.
pub struct Material {
    names: &'static str,
    /// kg/m^3, only where people measure it by volume
    pub density: f64,
    /// J/(kg K)
    pub heat: f64,
    /// Melting in degrees Celsius and kJ/kg, boiling likewise; at 1013 hPa
    pub melts: Option<(f64, f64)>,
    pub boils: Option<(f64, f64)>,
    /// W/(m K)
    pub conducts: f64,
    /// Millionths for each kelvin: of the length, and for liquids of the volume
    pub grows: f64,
    pub swells: f64,
}
impl Material {
    pub fn name(&self) -> &'static str {
        self.names.split('|').next().unwrap_or("")
    }
}
const fn solid(names: &'static str, heat: f64, conducts: f64, grows: f64) -> Material {
    Material { names, density: 0.0, heat, melts: None, boils: None, conducts, grows, swells: 0.0 }
}
const fn liquid(names: &'static str, density: f64, heat: f64, conducts: f64, swells: f64) -> Material {
    Material { names, density, heat, melts: None, boils: None, conducts, grows: 0.0, swells }
}
impl Material {
    const fn turns(mut self, melts: (f64, f64), boils: (f64, f64)) -> Material {
        if melts.1 > 0.0 { self.melts = Some(melts) }
        if boils.1 > 0.0 { self.boils = Some(boils) }
        self
    }
}
pub const ALL: &[Material] = &[
    liquid("water|liquid water|tap water|the water|coffee|tea|bath water|pool water|bath|bathtub|pool|swimming pool|boiler|water boiler|hot water tank|water tank|hot water cylinder|aquarium", 1000.0, 4186.0, 0.607, 207.0).turns((0.0, 333.5), (100.0, 2257.3)),
    Material { names: "ice|frozen water|ice cubes|melting ice", density: 917.0, heat: 2060.0, melts: Some((0.0, 333.5)), boils: None, conducts: 2.2, grows: 0.0, swells: 0.0 },
    solid("steam|water vapour|water vapor", 2010.0, 0.0, 0.0),
    Material { names: "air|dry air", density: 1.204, heat: 1005.0, melts: None, boils: None, conducts: 0.0257, grows: 0.0, swells: 3400.0 },
    solid("aluminium|aluminum|al", 897.0, 212.0, 23.0).turns((660.0, 397.0), (0.0, 0.0)),
    solid("copper|cu", 384.0, 397.0, 16.7).turns((1084.6, 206.8), (0.0, 0.0)),
    solid("brass", 0.0, 0.0, 19.0),
    solid("steel|a steel|structural steel|carbon steel|steel rail|rail|steel beam|railway track", 440.0, 0.0, 12.1),
    solid("iron|cast iron", 449.0, 0.0, 11.6),
    solid("stainless steel", 470.0, 15.1, 15.9),
    solid("gold|au", 128.0, 0.0, 14.1).turns((1064.0, 63.7), (0.0, 0.0)),
    solid("silver|ag", 235.0, 0.0, 19.2).turns((961.8, 110.7), (0.0, 0.0)),
    solid("lead|pb", 129.0, 35.4, 29.0).turns((327.5, 23.2), (0.0, 0.0)),
    solid("invar", 0.0, 13.8, 1.3),
    solid("diamond", 511.0, 0.0, 1.0),
    solid("glass|window glass|ordinary glass", 880.0, 0.9, 0.0),
    solid("pyrex|borosilicate glass|pyrex glass", 0.0, 0.0, 3.1),
    solid("quartz|fused quartz", 0.0, 0.0, 0.41),
    // How well concrete lets heat through goes from 0.2 to 2.2, by its density
    solid("concrete|a concrete", 900.0, 0.0, 12.0),
    solid("brick|bricks|a brick", 790.0, 0.89, 0.0),
    solid("granite", 790.0, 0.0, 0.0),
    solid("marble", 790.0, 0.0, 0.0),
    solid("wood|timber", 1630.0, 0.15, 0.0),
    solid("plasterboard|drywall|gypsum board", 1090.0, 0.16, 0.0),
    solid("glass wool|glasswool|fibreglass|fiberglass|mineral wool", 960.0, 0.036, 0.0),
    solid("dry snow|snow", 0.0, 0.11, 0.0),
    liquid("ethanol|alcohol|ethyl alcohol", 790.0, 2431.0, 0.0, 1094.0).turns((0.0, 0.0), (78.3, 837.0)),
    liquid("glycerin|glycerol|glycerine", 1261.0, 0.0, 0.0, 481.0),
    liquid("mercury|hg", 13550.0, 139.4, 0.0, 184.0).turns((-38.8, 11.5), (355.9, 295.2)),
    liquid("petrol|gasoline", 732.0, 2050.0, 0.0, 1180.0),
    liquid("benzene", 879.0, 1690.0, 0.0, 1221.0).turns((5.5, 127.4), (80.1, 394.0)),
    solid("ammonia", 2095.0, 0.0, 0.0).turns((0.0, 0.0), (-33.4, 1370.0)),
    solid("carbon dioxide|co2", 843.0, 0.0, 0.0),
    solid("nitrogen|n2|liquid nitrogen", 1040.0, 0.0, 0.0).turns((-210.0, 25.7), (-195.8, 199.4)),
    solid("oxygen|o2|liquid oxygen", 917.0, 0.0, 0.0).turns((-218.8, 13.9), (-183.0, 213.0)),
];
/// Above these degrees Celsius a material is no longer what its figures are for: it melts, boils, softens or burns. Rounded
/// down, and only for those without a melting or boiling point above.
const ENDS: &[(&str, f64, &str)] = &[
    ("steel", 1400.0, "melts"), ("iron", 1100.0, "melts"), ("brass", 900.0, "melts"), ("glass", 550.0, "gets soft"), ("concrete", 500.0, "falls apart"), ("brick", 1000.0, "gets soft"), ("granite", 1000.0, "melts"), ("wood", 200.0, "chars and burns"),
    ("glycerin", 290.0, "boils"),
];
impl Material {
    /// Where the figures end on the way between two temperatures, and why.
    pub fn end(&self, low: f64, high: f64) -> Option<(f64, &'static str)> {
        let on = |t: f64| low < t && high > t;
        self.melts.filter(|x| on(x.0)).map(|x| (x.0, "melts or freezes")).or(self.boils.filter(|x| on(x.0)).map(|x| (x.0, "boils or condenses"))).or_else(|| ENDS.iter().find(|e| e.0 == self.name() && on(e.1)).map(|e| (e.1, e.2)))
    }
}
pub fn material(t: &str) -> Option<&'static Material> {
    let t = fold(t.trim().trim_end_matches('?').trim());
    ALL.iter().find(|m| m.names.split('|').any(|n| n == t))
}
/// Gases by name with their molar mass in g/mol, from the IUPAC standard atomic weights of 2021; dry air from the US Standard
/// Atmosphere.
pub const GASES: &[(&str, f64)] = &[
    ("air|dry air", 28.9644), ("oxygen|o2", 31.998), ("nitrogen|n2", 28.014), ("hydrogen|h2", 2.016), ("helium|he", 4.0026), ("carbon dioxide|co2", 44.009), ("methane|ch4|natural gas", 16.043), ("propane|c3h8", 44.097), ("butane|c4h10", 58.124), ("argon|ar", 39.95),
    ("neon|ne", 20.180), ("chlorine|cl2", 70.90), ("ammonia|nh3", 17.031), ("carbon monoxide|co", 28.010), ("water vapour|water vapor|steam", 18.015), ("ozone|o3", 47.997), ("sulfur hexafluoride|sf6", 146.05), ("krypton|kr", 83.798), ("xenon|xe", 131.29), ("nitrous oxide|n2o|laughing gas", 44.013),
];
pub fn gas(t: &str) -> Option<&'static (&'static str, f64)> {
    let t = fold(t.trim().trim_end_matches('?').trim());
    let t = t.trim_end_matches(" gas").trim_end_matches(" molecules").trim_end_matches(" atoms");
    GASES.iter().find(|g| g.0.split('|').any(|n| n == t))
}
