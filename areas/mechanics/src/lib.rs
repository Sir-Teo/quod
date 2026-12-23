//! Mechanics and quantities. Most of it is formulas: when one of the lines below is built, it becomes an `Entry::relation`,
//! or an `Entry::system` where several formulas share their letters, and then answers for every letter. The kinds, `Mass`
//! or `Speed`, are in quod-area.
//!
//! Typical questions: how far does a ball fall in 3 s | force to accelerate 10 kg at 2 m/s^2 | escape velocity of mars |
//! what unit is kg m^2/s^3 | 80 dB
//! Truth: Checker solves the relation and puts the answer back; units checked by machine; textbook examples typed in by
//! hand with their page
//! Traps: `Mass`, `Speed`, `Force` and the other common kinds come from the contract and are not defined here; `g` as
//! gram or gravity; degrees Celsius as a point and as a difference; torque and energy have the same unit
//! Later: Rigid bodies, vectors in 3D, air resistance with differential equations
#![forbid(unsafe_code)]
use quod_area::{Area, Entry};

pub const AREA: Area = Area::new("mechanics", "Mechanics", &[
    // ---------- what is built ----------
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
    // ---------- what a quantity is ----------
    Entry::planned("QuantityUnit[q: Quantity] -> Text", "the unit of a quantity").ask(&["unit of {q}"]),
    Entry::planned("QuantityQ[e: Any] -> Truth", "is it a quantity?"),
    Entry::planned("UnitDimensions[unit: Words] -> List", "what a unit is made of: lengths, masses, times").ask(&["dimensions of {unit}"]),
    Entry::planned("UnitFamily[unit: Words] -> Any", "what a unit measures, and other units for it").ask(&["what (does|is) {unit} (measure|a unit of)"]),
    Entry::planned("CompatibleUnits[unit: Words] -> List", "other units for the same").ask(&["other units for {unit}", "units (like|compatible with) {unit}"]),
    Entry::planned("DimensionalCombinations[quantities: List] -> List", "products that have no unit"),
    Entry::planned("MeaningOf[q: Quantity] -> Any", "known things of about this size").ask(&["what is {q} like", "{q} (compared|in comparison)"]),
    Entry::planned("FormulaData[name: Words] -> Any", "the formulas of physics in this program, by name"),
    Entry::planned("FormulaLookup[words: Words] -> List", "names of formulas in which these words occur").ask(&["formula for {words}"]),
    Entry::planned("$UnitSystem -> Text", "the units that are used where nothing is said"),
    // ---------- straight motion ----------
    Entry::planned("UniformSpeed[s: Length, t: Time] -> Speed", "way divided by time").ask(&["average speed for {s} in {t}"]),
    Entry::planned("UniformAcceleration[u: Speed, v: Speed, t: Time] -> Acceleration", "change of speed divided by time").ask(&["acceleration from {u} to {v} in {t}"]),
    Entry::planned("AcceleratedWay[a: Acceleration, t: Time, u: Speed = Quantity[0, \"m/s\"]] -> Length", "the way under a steady acceleration").ask(&["distance with acceleration {a} for {t} [from {u}]"]),
    Entry::planned("SpeedAfterWay[u: Speed, a: Acceleration, s: Length] -> Speed", "the speed after a way under a steady acceleration"),
    Entry::planned("FreeFall[t: Time] -> Length", "the way that a body falls without air").ask(&["how far does (a ball|a stone|an object|something) fall in {t}"]),
    Entry::planned("FallTime[h: Length] -> Time", "how long a fall takes without air").ask(&["how long does it take to fall {h}", "time to fall {h}"]),
    Entry::planned("ImpactSpeed[h: Length] -> Speed", "the speed at the end of a fall without air").ask(&["speed after falling {h}", "impact speed from {h}"]),
    Entry::planned("BrakingDistance[v: Speed, Friction -> Number = 7/10] -> Length", "the way until a car stands, by the friction of its tyres").ask(&["braking distance (from|at) {v}"]),
    Entry::planned("StoppingDistance[v: Speed, Friction -> Number = 7/10, Reaction -> Time = Quantity[1, \"s\"]] -> Length", "reaction and braking together").ask(&["stopping distance (from|at) {v}"]),
    // ---------- thrown bodies ----------
    Entry::planned("ProjectileRange[v: Speed, alpha: Angle] -> Length", "how far a thrown body flies, without air, over level ground").ask(&["range of a projectile at {v} and {alpha}", "projectile {v} {alpha}"]),
    Entry::planned("ProjectileHeight[v: Speed, alpha: Angle] -> Length", "how high it rises").ask(&["maximum height of a projectile at {v} and {alpha}"]),
    Entry::planned("ProjectileTime[v: Speed, alpha: Angle] -> Time", "how long it flies").ask(&["flight time of a projectile at {v} and {alpha}"]),
    Entry::planned("ProjectilePlot[v: Speed, alpha: Angle] -> Drawing", "the path of a thrown body, with handles for speed and angle").ask(&["draw (the path of|) a projectile at {v} and {alpha}"]),
    // ---------- forces ----------
    Entry::planned("NewtonForce[m: Mass, a: Acceleration] -> Force", "mass times acceleration").ask(&["force to accelerate {m} at {a}", "force on {m} at {a}"]),
    Entry::planned("WeightForce[m: Mass] -> Force", "how strongly the Earth pulls at a body").ask(&["weight of {m} in newtons", "how much does {m} weigh in newtons"]),
    Entry::planned("WeightOn[m: Mass, place: Words] -> Force", "what a body weighs on another planet or the Moon").ask(&["weight of {m} on {place}"]),
    Entry::planned("FrictionForce[mu: Number, n: Force] -> Force", "friction coefficient times the force that presses").ask(&["friction force with coefficient {mu} and normal force {n}"]),
    Entry::planned("InclineForce[m: Mass, alpha: Angle] -> Force", "what pulls a body down a slope").ask(&["force down a slope of {alpha} on {m}"]),
    Entry::planned("InclineAcceleration[alpha: Angle, Friction -> Number = 0] -> Acceleration", "how a body gets faster on a slope with friction").ask(&["acceleration down a slope of {alpha}"]),
    Entry::planned("CentripetalForce[m: Mass, v: Speed, r: Length] -> Force", "what holds a body on a circle").ask(&["centripetal force on {m} at {v} (in|on) a (circle|curve) of radius {r}"]),
    Entry::planned("CentripetalAcceleration[v: Speed, r: Length] -> Acceleration", "speed squared divided by the radius").ask(&["centripetal acceleration (at|) {v} {r}"]),
    Entry::planned("GForce[a: Acceleration] -> Number", "an acceleration as a multiple of standard gravity").ask(&["{a} in g"]),
    Entry::planned("BankAngle[v: Speed, r: Length] -> Angle", "the slope of a road on which a car needs no friction").ask(&["bank angle for {v} and radius {r}"]),
    Entry::planned("DragForce[rho: MassDensity, v: Speed, c: Number, s: Surface] -> Force", "the resistance of air or water at higher speeds"),
    Entry::planned("TerminalSpeed[m: Mass, s: Surface, c: Number = 1] -> Speed", "the speed at which the air carries the whole weight").ask(&["terminal (speed|velocity) of {m} with area {s}"]),
    Entry::planned("PressureOf[f: Force, s: Surface] -> Pressure", "force divided by area").ask(&["pressure of {f} on {s}"]),
    // ---------- work, energy, power ----------
    Entry::planned("WorkDone[f: Force, s: Length] -> Energy", "force times way").ask(&["work (of|done by|) {f} over {s}"]),
    Entry::planned("MechanicalPower[w: Energy, t: Time] -> Power", "work divided by time").ask(&["power of {w} in {t}"]),
    Entry::planned("PowerAtSpeed[f: Force, v: Speed] -> Power", "force times speed").ask(&["power of {f} at {v}"]),
    Entry::planned("MechanicalEfficiency[out: Energy, in: Energy] -> Number", "what comes out as a part of what goes in").ask(&["efficiency of {out} out of {in}"]),
    Entry::planned("SpringEnergy[k: Stiffness, x: Length] -> Energy", "what a stretched spring holds").ask(&["energy of a spring of {k} stretched (by|) {x}"]),
    Entry::planned("RotationalEnergy[j: Inertia, w: AngularSpeed] -> Energy", "the energy of a body that turns"),
    Entry::planned("EnergyMass[m: Mass] -> Energy", "the energy of a mass at rest, by Einstein").ask(&["energy (of|in) {m} by E = mc^2", "mass energy of {m}"]),
    // ---------- impulse and collisions ----------
    Entry::planned("Impulse[f: Force, t: Time] -> Momentum", "force times time").ask(&["impulse of {f} for {t}"]),
    Entry::planned("ElasticCollision[m1: Mass, v1: Speed, m2: Mass, v2: Speed] -> List", "the speeds after a collision that loses no energy").ask(&["elastic collision of {m1} at {v1} and {m2} at {v2}"]),
    Entry::planned("InelasticCollision[m1: Mass, v1: Speed, m2: Mass, v2: Speed] -> Speed", "the speed of two bodies that stick together").ask(&["inelastic collision of {m1} at {v1} and {m2} at {v2}"]),
    Entry::planned("RecoilSpeed[m1: Mass, v1: Speed, m2: Mass] -> Speed", "how fast a gun or a boat moves back"),
    Entry::planned("RocketSpeed[exhaust: Speed, before: Mass, after: Mass] -> Speed", "how much faster a rocket gets, by Tsiolkovsky").ask(&["rocket speed with exhaust {exhaust} from {before} to {after}"]),
    // ---------- springs and swinging ----------
    Entry::planned("SpringForce[k: Stiffness, x: Length] -> Force", "stiffness times stretch, by Hooke").ask(&["force of a spring of {k} stretched (by|) {x}", "spring {k} stretched {x}"]),
    Entry::planned("SpringPeriod[m: Mass, k: Stiffness] -> Time", "how long one swing of a mass on a spring takes").ask(&["period of {m} on a spring of {k}"]),
    Entry::planned("PendulumPeriod[l: Length] -> Time", "how long one swing of a pendulum takes, for small swings").ask(&["period of a {l} pendulum", "period of a pendulum of (length|) {l}"]),
    Entry::planned("PhysicalPendulumPeriod[j: Inertia, m: Mass, d: Length] -> Time", "the same for a body of any shape"),
    Entry::planned("SeriesStiffness[springs: List] -> Stiffness", "springs one behind the other").ask(&["springs {springs} in series"]),
    Entry::planned("ParallelStiffness[springs: List] -> Stiffness", "springs side by side").ask(&["springs {springs} in parallel"]),
    Entry::planned("DampedOscillation[m: Mass, k: Stiffness, d: Any] -> Any", "swinging with friction: which of the three ways, period, decay"),
    // ---------- turning ----------
    Entry::planned("TorqueOf[f: Force, arm: Length] -> Torque", "force times lever arm").ask(&["torque of {f} (at|with) (a|) {arm} [lever]"]),
    Entry::planned("AngularSpeedOf[f: Frequency] -> AngularSpeed", "turns per time as an angle per time").ask(&["{f} as angular speed"]),
    Entry::planned("RimSpeed[f: Frequency, r: Length] -> Speed", "how fast the edge of a wheel moves").ask(&["rim speed of a wheel of radius {r} at {f}"]),
    Entry::planned("AngularMomentum[j: Inertia, w: AngularSpeed] -> Any", "inertia times angular speed"),
    Entry::planned("InertiaOf[body: Words, m: Mass, r: Length] -> Inertia", "how hard it is to turn a ball, a disc, a rod").ask(&["moment of inertia of a {body} of {m} and {r}"]),
    Entry::planned("TorquePower[t: Torque, f: Frequency] -> Power", "the power of a shaft").ask(&["power of {t} at {f}"]),
    // ---------- simple machines ----------
    Entry::planned("LeverForce[f: Force, a: Length, b: Length] -> Force", "what a lever makes of a force").ask(&["lever with {f} at {a} and {b}"]),
    Entry::planned("PulleyForce[f: Force, ropes: Integer] -> Force", "what a block and tackle leaves to be pulled").ask(&["pulley with {ropes} ropes and {f}"]),
    Entry::planned("RampForce[f: Force, h: Length, l: Length] -> Force", "what a ramp leaves to be pushed"),
    Entry::planned("GearSpeed[f: Frequency, driving: Integer, driven: Integer] -> Frequency", "how fast the second wheel turns").ask(&["gears with {driving} and {driven} teeth at {f}"]),
    Entry::planned("ScrewForce[t: Torque, lead: Length] -> Force", "how strongly a screw presses, without friction"),
    Entry::planned("CenterOfMass[masses: List, places: List] -> Any", "where bodies balance").ask(&["center of mass of {masses} at {places}"]),
    Entry::planned("SeesawBalance[m1: Mass, d1: Length, m2: Mass] -> Length", "where the second person has to sit"),
    // ---------- gravity and orbits ----------
    Entry::planned("GravityForce[m1: Mass, m2: Mass, r: Length] -> Force", "how two bodies attract each other, by Newton").ask(&["gravity between {m1} and {m2} at {r}"]),
    Entry::planned("SurfaceGravity[m: Mass, r: Length] -> Acceleration", "the pull at the surface of a body").ask(&["surface gravity of a body of {m} and radius {r}"]),
    Entry::planned("EscapeSpeed[m: Mass, r: Length] -> Speed", "how fast something has to be to leave for ever").ask(&["escape (speed|velocity) of a body of {m} and radius {r}"]),
    Entry::planned("EscapeSpeedOf[body: Words] -> Speed", "the same for a planet by its name").ask(&["escape (speed|velocity) of {body}"]),
    Entry::planned("CircularOrbitSpeed[m: Mass, r: Length] -> Speed", "the speed on a circle around a mass"),
    Entry::planned("OrbitPeriod[m: Mass, a: Length] -> Time", "how long a round takes, by Kepler and Newton").ask(&["period of an orbit at {a} around {m}"]),
    Entry::planned("EarthOrbit[height: Length] -> Any", "speed and period of a satellite at a height above the Earth").ask(&["(orbit|satellite) at (a height of|) {height}"]),
    // ---------- where Newton is not enough ----------
    Entry::planned("LorentzFactor[v: Speed] -> Number", "by how much clocks go slower and lengths are shorter").ask(&["(time dilation|lorentz factor) at {v}"]),
    Entry::planned("RelativisticKineticEnergy[m: Mass, v: Speed] -> Energy", "the energy of motion at speeds near that of light"),
    Entry::planned("AddedSpeeds[u: Speed, v: Speed] -> Speed", "two speeds added as Einstein does it").ask(&["add the speeds {u} and {v}"]),
]);
