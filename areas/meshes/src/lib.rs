//! Fields on shapes: how warm it is at a place of a plate, how a sheet is stressed, how a bar resists twisting, how a string
//! and a drum swing.
//!
//! Typical questions: temperature in the middle of a square plate with one side at 100 C and the others at 0 C | how long until
//! the middle of a 10 cm steel ball at 20 C reaches 90 C in water at 100 C | stress concentration of a 10 mm hole in a 50 mm wide
//! plate | torsion constant of a rectangle 50 x 100 mm | ground temperature 2 m deep | heat equation u_t = u_xx, u(0,t) = u(1,t) = 0, u(x,0) = x(1-x)
//! Truth: the series of separation summed with mpmath; MathWorld for the square bar; the elliptic membrane LE1 of NAFEMS;
//! the plate with a hole against complex potentials fitted at the border, without a mesh
//! Traps: a coloured picture proves nothing, so a value with an estimate of its error stands first; corners where the stress
//! has no limit; sides nobody spoke of; at most 60 000 unknowns, else refused
//! Later: solids in space, contact and flow; sides that give heat to the air; meshes that become finer where it matters
#![forbid(unsafe_code)]
use quod_area::{Area, Basis::Exact, Basis::Machine, Entry};
mod mesh;
mod plate;
mod sheet;
mod time;
mod tool;
mod twist;

macro_rules! what { () => { "[(what is|what's|what are|calculate|compute|find|work out|determine|show|give me)] [the] " } }
macro_rules! square { () => { "HeatPlate[{Quantity[1, \"m\"], Quantity[1, \"m\"]}, {\"left\" -> Quantity[100, \"degC\"], \"top\" -> Quantity[0, \"degC\"], \"right\" -> Quantity[0, \"degC\"], \"bottom\" -> Quantity[0, \"degC\"]}]" } }
macro_rules! corner { () => { "HeatPlate[{{Quantity[0, \"m\"], Quantity[0, \"m\"]}, {Quantity[2, \"m\"], Quantity[0, \"m\"]}, {Quantity[2, \"m\"], Quantity[1, \"m\"]}, {Quantity[1, \"m\"], Quantity[1, \"m\"]}, {Quantity[1, \"m\"], Quantity[2, \"m\"]}, {Quantity[0, \"m\"], Quantity[2, \"m\"]}}, {Quantity[0, \"degC\"], Quantity[0, \"degC\"], Quantity[0, \"degC\"], Quantity[0, \"degC\"], Quantity[100, \"degC\"], \"insulated\"}]" } }
macro_rules! sheet { () => { "PulledSheet[{{Quantity[0, \"mm\"], Quantity[0, \"mm\"]}, {Quantity[100, \"mm\"], Quantity[0, \"mm\"]}, {Quantity[100, \"mm\"], Quantity[50, \"mm\"]}, {Quantity[0, \"mm\"], Quantity[50, \"mm\"]}}, {\"free\", Quantity[10, \"MPa\"], \"free\", \"fixed\"}, {}]" } }
const PLATE: &str = "Laplace's equation for heat at rest: separation of variables for rectangles, three meshes of triangles for other shapes; the two are compared with each other and with mpmath";
const BODY: &str = "The heat equation in a wall, a long cylinder and a ball whose surface has the outer temperature at once, by separation of variables; compared with mpmath";
const GROUND: &str = "T. Kusuda and P. R. Achenbach, Earth temperature and thermal diffusivity at selected stations in the United States, NBS Report 8972, 1965 (public domain): most diffusivities lie between 0.015 and 0.035 ft^2/h; a yearly wave in the heat equation";
const TWIST: &str = "Saint-Venant's theory; the square bar as in MathWorld, Torsional Rigidity: 0.140577 a^4; other shapes on three meshes of triangles";
const HOLE: &str = "Plane stress on three meshes of triangles; compared with complex potentials fitted at the border without a mesh, and with 3 for an endless plate (Kirsch)";
const SHEET: &str = "Plane stress on three meshes of triangles with six points; the method gives the published 92.7 MPa of the elliptic membrane LE1 of NAFEMS";
const SINES: &str = "Separation of variables; the coefficients by integrating by parts in fractions, compared with SymPy 1.14";
const STRING: &str = "The wave equation of a string; the coefficients compared with SymPy 1.14";
const DRUM: &str = "The zeros of the functions of Bessel, compared with mpmath";

pub const AREA: Area = Area::new("meshes", "Fields: heat, stress, twist and waves", &[
    // ---------- heat at rest ----------
    Entry::value("HeatPlate", "a flat plate with its size or its corners, and for every side a temperature or insulated").formed(plate::formed).read(plate::read).only("plate&~&side|plate&~&edge|plate&insul|slab&~&side").said(plate::said).short(plate::said)
        .samples(&[("square plate with left side at 100 C and the others at 0 C", square!()), ("plate 20 x 10 cm, left side 100 C, other sides 20 C", "HeatPlate[{Quantity[20, \"cm\"], Quantity[10, \"cm\"]}, {\"left\" -> Quantity[100, \"degC\"], \"top\" -> Quantity[20, \"degC\"], \"right\" -> Quantity[20, \"degC\"], \"bottom\" -> Quantity[20, \"degC\"]}]")]),
    Entry::kind("PlatePlace", "a place on a plate: the middle, or two lengths from the lower left corner", plate::is_place).read(plate::read_place).samples(&[("the middle", "\"middle\""), ("(5, 3) cm", "{Quantity[5, \"cm\"], Quantity[3, \"cm\"]}")]),
    Entry::run("PlateTemperature[plate: HeatPlate, at: PlatePlace = \"middle\"] -> List", "how warm it is at a place of a plate whose sides are kept at given temperatures", Machine, plate::temperature).cite(PLATE).cards(&[("The whole plate", "PlateTemperaturePlot[plate, at]")])
        .ask(&[concat!(what!(), "(temperature|temp) (in|at|of) {at} (of|in|on) (a|an|the|my|) {plate}"), "how (warm|hot|cold) is (it|) (in|at|) {at} (of|in|on) (a|an|the|) {plate}", "{plate} (temperature|temp) (in|at) {at}", concat!(what!(), "(temperature|steady temperature|steady state temperature|temperature distribution|steady-state temperature distribution|heat distribution) (of|in|on|for) (a|an|the|) {plate}"), "{plate} (temperature|temperature distribution)"])
        .examples(&[("temperature in the middle of a square plate with left side at 100 C and the others at 0 C", "{\"temperature\" -> Quantity[25, \"degC\"], \"error below\" -> Quantity[1/10000, \"K\"]}"),
            ("temperature at (5, 5) cm of a plate 20 x 10 cm, left side 100 C, other sides 20 C", "PlateTemperature[HeatPlate[{Quantity[20, \"cm\"], Quantity[10, \"cm\"]}, {\"left\" -> Quantity[100, \"degC\"], \"top\" -> Quantity[20, \"degC\"], \"right\" -> Quantity[20, \"degC\"], \"bottom\" -> Quantity[20, \"degC\"]}], {Quantity[5, \"cm\"], Quantity[5, \"cm\"]}]"),
            (concat!("PlateTemperature[", square!(), ", {Quantity[0, \"m\"], Quantity[0, \"m\"]}]"), "refused corner")]),
    Entry::run("PlateTemperaturePlot[plate: HeatPlate, at: PlatePlace = \"middle\"] -> Drawing", "a plate in colours with lines of equal temperature, and the value at one place", Machine, plate::picture).cite(PLATE)
        .ask(&["(draw|plot|show|show me|picture of|map of) (the|) (temperature|heat|isotherms|temperature distribution) (of|in|on) (a|an|the|) {plate}", "(heat map|heatmap|isotherms) (of|in) (a|an|the|) {plate}"])
        .examples(&[(concat!("Head[PlateTemperaturePlot[", square!(), "]]"), "Drawing")]),
    Entry::run("PlateMeshCheck[plate: HeatPlate, at: PlatePlace = \"middle\"] -> Any", "the temperature at a place on three meshes, each twice as fine as the last, and how fast they settle", Machine, plate::check).cite(PLATE)
        .ask(&["(mesh check|convergence|mesh convergence|convergence study) (of|for|) (a|an|the|) {plate}"])
        .examples(&[(concat!("Head[PlateMeshCheck[", corner!(), ", {Quantity[1/2, \"m\"], Quantity[1/2, \"m\"]}]]"), "Tabular")]),
    // ---------- heat on its way ----------
    Entry::kind("HeatBody", "the form of a body that warms or cools: a wall, a cylinder or a ball", time::is_body).read(time::read_body).samples(&[("ball", "\"ball\""), ("slab", "\"wall\"")]),
    Entry::kind("HeatPath", "what heat goes through: a material with figures in the tables here, or its thermal diffusivity", time::is_path).read(time::read_path).samples(&[("copper", "\"copper\""), ("0.14 mm^2/s", "Quantity[7/50, \"mm^2/s\"]")]),
    Entry::run("MiddleTemperature[body: HeatBody, thick: Length, material: HeatPath, from: Temperature, outside: Temperature, after: Time] -> Temperature", "how warm the middle of a wall, a cylinder or a ball is some time after its surface has got another temperature", Machine, time::middle).cite(BODY)
        .ask(&["how (warm|hot|cold) is the (middle|centre|center|core|inside) of a {thick} [thick] {material} {body} (at|from|of|starting at) {from} after {after} in (a|) [(water|oil|bath|ice water|air)] [(at|of)] {outside}", concat!(what!(), "(temperature|core temperature) in the (middle|centre|center) of a {thick} [thick] {material} {body} (at|from|starting at) {from} after {after} in (a|) [(water|oil|bath|ice water)] [(at|of)] {outside}")])
        .examples(&[("MiddleTemperature[\"wall\", Quantity[2, \"cm\"], Quantity[20, \"mm^2/s\"], Quantity[20, \"degC\"], Quantity[100, \"degC\"], Quantity[1, \"s\"]]", "Quantity[1911/50, \"degC\"]")]),
    Entry::run("TimeToMiddle[body: HeatBody, thick: Length, material: HeatPath, from: Temperature, outside: Temperature, goal: Temperature] -> Time", "how long it takes until the middle of a wall, a cylinder or a ball has a temperature", Machine, time::until).cite(BODY)
        .ask(&["how long (until|till|before|does it take until|does it take for|for) the (middle|centre|center|core|inside) of a {thick} [thick] {material} {body} (at|from|of|starting at) {from} (reaches|to reach|gets to|to get to|is at|is) {goal} in (a|) [(water|oil|bath|ice water|air)] [(at|of)] {outside}", "how long (until|till|before|does it take until|does it take for|for) the (middle|centre|center|core|inside) of a {thick} [thick] {material} {body} (at|from|of|starting at) {from} in (a|) [(water|oil|bath|ice water|air)] [(at|of)] {outside} (reaches|to reach|gets to|to get to|is at|is) {goal}"])
        .examples(&[("TimeToMiddle[\"wall\", Quantity[2, \"cm\"], Quantity[20, \"mm^2/s\"], Quantity[20, \"degC\"], Quantity[100, \"degC\"], Quantity[120, \"degC\"]]", "refused between")]),
    Entry::run("GroundTemperature[depth: Length, coldest: Temperature, warmest: Temperature] -> List", "how cold and how warm it gets in the ground at a depth, from the coldest and the warmest month at the surface", Machine, time::ground).cite(GROUND)
        .ask(&[concat!(what!(), "(ground temperature|soil temperature|temperature of the ground|temperature in the ground|temperature underground) {depth} (deep|down|below the surface|below ground|underground|) (with|between|if it is|when it is|for|) {coldest} (in|) [(january|winter|the coldest month)] (and|to) {warmest} (in|) [(july|summer|the warmest month)]"), "how (warm|cold) is (it|the ground|the soil) {depth} (deep|down|below the surface|below ground|underground|) (with|between|if it is|when it is|for|) {coldest} (in|) [(january|winter|the coldest month)] (and|to) {warmest} (in|) [(july|summer|the warmest month)]"])
        .examples(&[("ground temperature 2 m deep with 0 C in winter and 20 C in summer", "GroundTemperature[Quantity[2, \"m\"], Quantity[0, \"degC\"], Quantity[20, \"degC\"]]")]),
    Entry::run("GroundSwing[depth: Length] -> List", "how much of the change between summer and winter is left at a depth in the ground, and how late it comes", Machine, time::share).cite(GROUND)
        .ask(&[concat!(what!(), "(ground temperature|soil temperature|temperature of the ground|temperature in the ground|temperature underground) (at|) {depth} (deep|down|depth|below the surface|below ground|underground|)"), "how (warm|cold) is (it|the ground|the soil) (at|) {depth} (deep|down|below the surface|below ground|underground)", "how (warm|cold) is (it|the ground|the soil) {depth} (deep|down|below the surface|below ground|underground) in (summer|winter)"])
        .examples(&[("how warm is the ground 2 m deep", "GroundSwing[Quantity[2, \"m\"]]")]),
    // ---------- solved with sines ----------
    Entry::value("SineProblem", "the heat equation or the wave equation on a piece of a line that is held at 0 at both ends, with its beginning").formed(time::formed).read(time::read).only("u&=&x,0|f(x)&=").said(time::said).short(time::said)
        .samples(&[("u_t = u_xx, u(0,t) = u(1,t) = 0, u(x,0) = x(1-x)", "SineProblem[\"heat\", x (1 - x), 1, 1]"), ("u_tt = 4 u_xx, u(0,t) = u(pi,t) = 0, u(x,0) = sin(x), u_t(x,0) = 0", "SineProblem[\"wave\", Sin[x], Pi, 2]")]),
    Entry::run("SineSolve[problem: SineProblem] -> Any", "the solution of the heat equation or the wave equation with both ends at 0, by separation of variables", Exact, time::solve).cite(SINES).cards(&[("At five times", "SinePlot[problem]")])
        .ask(&["(solve|solution of|solve the|) [the] [(heat equation|wave equation|diffusion equation|pde|partial differential equation)] {problem}", "(separation of variables|fourier series solution) (for|of) {problem}"])
        .examples(&[("solve u_t = u_xx, u(0,t) = u(pi,t) = 0, u(x,0) = 3 sin(2x)", "3 E^(-4 t) Sin[2 x]"), ("solve u_tt = 4 u_xx, u(0,t) = u(pi,t) = 0, u(x,0) = sin(x), u_t(x,0) = 0", "Cos[2 t] Sin[x]"), ("SineSolve[SineProblem[\"heat\", Exp[x], 1, 1]]", "refused polynomial")]),
    Entry::run("SinePlot[problem: SineProblem] -> Drawing", "the solution of the heat equation or the wave equation at five times", Machine, time::curves).cite(SINES)
        .ask(&["(draw|plot|show|show me|picture of) (the|) (solution of|) [the] [(heat equation|wave equation)] {problem}"]).examples(&[("Head[SinePlot[SineProblem[\"heat\", x (1 - x), 1, 1]]]", "Drawing")]),
    // ---------- strings and drums ----------
    Entry::kind("StringPart", "where a string is plucked, as a part of its length", time::is_part).read(time::read_part).samples(&[("middle", "1/2"), ("1/5", "1/5")]),
    Entry::run("PluckedOvertones[place: StringPart = 1/2] -> List", "how strong each overtone is in a string that is plucked at a place", Machine, time::overtones).cite(STRING).cards(&[("How the string moves", "PluckedStringPlot[place, 1/8]")])
        .ask(&[concat!(what!(), "(overtones|harmonics|partials) (of|in) a (string|guitar string) (plucked|picked) (at|in|) {place}"), "which (overtones|harmonics|partials) (does|has) a (string|guitar string) (plucked|picked) (at|in|) {place} (have|)", "which (overtones|harmonics|partials) are missing (in|when|if) a (string|guitar string) (is|) (plucked|picked) (at|in|) {place}", "(plucked string|string plucked|guitar string plucked) (at|in|) {place}"])
        .examples(&[("overtones of a string plucked in the middle", "{\"tone 1\" -> Quantity[100, \"%\"], \"tone 2\" -> Quantity[0, \"%\"], \"tone 3\" -> Quantity[1111/100, \"%\"], \"tone 4\" -> Quantity[0, \"%\"], \"tone 5\" -> Quantity[4, \"%\"], \"tone 6\" -> Quantity[0, \"%\"], \"tone 7\" -> Quantity[2041/1000, \"%\"], \"tone 8\" -> Quantity[0, \"%\"]}")]),
    Entry::run("PluckedStringPlot[place: StringPart = 1/2, time: Number = 1/8] -> Drawing", "how a plucked string looks after a part of a whole swing", Machine, time::string_picture).cite(STRING)
        .ask(&["(draw|plot|show|picture of) a (plucked string|string plucked) (at|in|) {place}", "how does a (plucked string|string plucked) (at|in|) {place} move"]).examples(&[("Head[PluckedStringPlot[1/3, 1/4]]", "Drawing"), ("PluckedStringPlot[1/3, 2]", "refused whole swing")]),
    Entry::run("DrumTones[] -> List", "the lowest tones of a round drum against the lowest one", Machine, time::drum).cite(DRUM).cards(&[("A mode with one line that stands still", "DrumPlot[1, 1]")])
        .ask(&[concat!(what!(), "(overtones|modes|tones|vibration modes|frequencies|harmonics) of a (round|circular|) (drum|drumhead|membrane|drum skin)"), "how does a (drum|drumhead|drum skin|membrane) vibrate", "why does a drum have no clear pitch", "(drum modes|modes of vibration of a drum|vibrating drum|vibrating membrane|circular membrane modes)"])
        .examples(&[("overtones of a drum", "{\"mode 0, 1\" -> 1, \"mode 1, 1\" -> 1593/1000, \"mode 2, 1\" -> 267/125, \"mode 0, 2\" -> 459/200, \"mode 3, 1\" -> 2653/1000, \"mode 1, 2\" -> 2917/1000, \"mode 4, 1\" -> 631/200, \"mode 2, 2\" -> 7/2}")]),
    Entry::run("DrumTone[across: Length, tension: Quantity, weight: Quantity] -> Frequency", "the lowest tone of a round skin from its diameter, its tension in N/m and its weight in kg/m^2", Machine, time::drum_tone).cite(DRUM)
        .examples(&[("DrumTone[Quantity[30, \"cm\"], Quantity[3000, \"N/m\"], Quantity[1/4, \"kg/m^2\"]]", "Quantity[2795/10, \"Hz\"]")]),
    Entry::run("RectangularDrumTones[wide: Length, high: Length] -> List", "the lowest tones of a skin with four sides against the lowest one", Machine, time::box_drum).cite("Sqrt[(m/a)^2 + (n/b)^2], by separation of variables")
        .ask(&[concat!(what!(), "(overtones|modes|tones|vibration modes) of a (rectangular|square) (drum|membrane|skin) {wide} (x|by) {high}")])
        .examples(&[("modes of a square membrane 1 m by 1 m", "RectangularDrumTones[Quantity[1, \"m\"], Quantity[1, \"m\"]]")]),
    Entry::run("DrumPlot[lines: Integer, circles: Integer] -> Drawing", "a round drum seen from above in one of its modes", Machine, time::drum_picture).cite(DRUM)
        .ask(&["(draw|plot|show|show me|picture of|) [the] (drum mode|mode of a drum|membrane mode) {lines} [(and|,)] {circles}"]).examples(&[("Head[DrumPlot[2, 1]]", "Drawing"), ("DrumPlot[2, 0]", "refused second number")]),
    // ---------- twisted bars ----------
    Entry::run("TorsionConstant[shape: AnyShape] -> SecondMomentOfArea", "how a bar resists twisting: the torsion constant of its cross-section", Machine, twist::constant).cite(TWIST).cards(&[("The stress function", "TorsionPlot[shape]")])
        .ask(&[concat!(what!(), "(torsion constant|torsional constant|torsional stiffness constant|torsion stiffness|saint-venant constant|st venant constant) (of|for) (a|an|the|) {shape}"), "{shape} (torsion constant|torsional constant)"])
        .examples(&[("torsion constant of a rectangle 50 x 100 mm", "Quantity[285852/1000, \"cm^4\"]"), ("torsion constant of a circle 40 mm", "Quantity[251327/10000, \"cm^4\"]"), ("torsion constant of a rectangle 1 x 1 m", "Quantity[140577/1000000, \"m^4\"]")]),
    Entry::run("TorsionStress[shape: AnyShape, torque: Torque] -> Pressure", "the largest shear stress in a twisted bar that is not round", Machine, twist::stress).cite(TWIST).cards(&[("The stress function", "TorsionPlot[shape]")])
        .ask(&[concat!(what!(), "(shear stress|torsion stress|torsional stress|stress) in a (twisted|) (bar|) {shape} (bar|) (under|with|twisted by|at) [(a torque of|torque)] {torque} [(torque|of torque)]")])
        .examples(&[("shear stress in a twisted bar rectangle 20 x 40 mm with 100 N*m", "TorsionStress[{\"rectangle\", Quantity[20, \"mm\"], Quantity[40, \"mm\"]}, Quantity[100, \"N*m\"]]"),
            ("TorsionStress[{\"L\", Quantity[100, \"mm\"], Quantity[50, \"mm\"], Quantity[8, \"mm\"]}, Quantity[10, \"N*m\"]]", "refused sharp corner")]),
    Entry::run("TwistAngle[shape: AnyShape, torque: Torque, long: Length, stiffness: Pressure] -> Angle", "by how much a bar of any cross-section turns: torque by length over shear modulus and torsion constant", Machine, twist::angle).cite(TWIST)
        .ask(&["(how much|how far) does a {long} [long] (bar|rod|) {shape} (bar|) twist (under|with|by) {torque} [torque] (with|at|and|) [(shear modulus|g =|g)] {stiffness}"])
        .examples(&[("TwistAngle[{\"rectangle\", Quantity[1, \"cm\"], Quantity[1, \"cm\"]}, Quantity[10, \"N*m\"], Quantity[1, \"m\"], Quantity[80, \"GPa\"]]", "TwistAngle[{\"rectangle\", Quantity[10, \"mm\"], Quantity[10, \"mm\"]}, Quantity[10, \"N*m\"], Quantity[100, \"cm\"], Quantity[80, \"GPa\"]]")]),
    Entry::run("TorsionPlot[shape: AnyShape] -> Drawing", "a twisted cross-section with the lines along which the shear stress runs", Machine, twist::plot).cite(TWIST).taken("Sharp corners")
        .examples(&[("Head[TorsionPlot[{\"rectangle\", Quantity[20, \"mm\"], Quantity[40, \"mm\"]}]]", "Drawing")]),
    Entry::run("SkinBulge[wide: Length, high: Length, pressure: Pressure, tension: Quantity] -> Length", "how far a soap film or a skin with four sides bulges under pressure", Machine, twist::skin).cite("Poisson's equation on a rectangle by separation of variables; compared with mpmath")
        .examples(&[("SkinBulge[Quantity[1, \"m\"], Quantity[1, \"m\"], Quantity[1, \"Pa\"], Quantity[1, \"N/m\"]]", "Quantity[7367/100, \"mm\"]")]),
    // ---------- sheets ----------
    Entry::run("HoleStressFactor[hole: Length, wide: Length] -> List", "how many times larger the stress beside a round hole in a pulled plate is", Machine, sheet::hole_factor).cite(HOLE).cards(&[("The stress round the hole", "HolePlot[hole, wide]")])
        .ask(&[concat!(what!(), "(stress concentration|stress concentration factor|stress raising factor|kt|notch factor) (of|for|at|around) (a|an|the|) {hole} [round] hole in (a|an|the|) {wide} [wide] (plate|strip|sheet|bar|flat bar|)"), concat!(what!(), "(stress concentration|stress concentration factor|kt) (for|of|in) (a|an|) {wide} [wide] (plate|strip|sheet|flat bar) with (a|an|) {hole} [round] hole")])
        .examples(&[("stress concentration factor for a 10 mm hole in a 50 mm wide plate", "HoleStressFactor[Quantity[1, \"cm\"], Quantity[5, \"cm\"]]"), ("stress concentration of a 60 mm hole in a 50 mm wide plate", "refused wider")]),
    Entry::run("HoleStress[hole: Length, wide: Length, pull: Pressure] -> List", "the largest stress in a plate with a round hole that is pulled", Machine, sheet::hole_stress).cite(HOLE).cards(&[("The stress round the hole", "HolePlot[hole, wide]")])
        .ask(&[concat!(what!(), "[(max|maximum|largest)] stress (at|around|beside|near|next to) (a|an|the|) {hole} [round] hole in (a|an|the|) {wide} [wide] (plate|strip|sheet|flat bar) (pulled|under tension|loaded|stretched|) (with|by|at|of|under) {pull}"), concat!(what!(), "[(max|maximum|largest)] stress in (a|an|the|) {wide} [wide] (plate|strip|sheet|flat bar) with (a|an|) {hole} [round] hole (pulled|under tension|loaded|stretched|under) (with|by|at|of|) {pull}")])
        .examples(&[("maximum stress in a 50 mm wide plate with a 10 mm hole pulled with 100 MPa", "HoleStress[Quantity[1, \"cm\"], Quantity[5, \"cm\"], Quantity[100, \"MPa\"]]")]),
    Entry::run("HolePlot[hole: Length, wide: Length] -> Drawing", "the stress round a hole in a pulled plate", Machine, sheet::hole_plot).cite(HOLE)
        .ask(&["(draw|plot|show|show me|picture of) (the|) stress (around|round|at|near) (a|an|the|) {hole} hole in (a|an|the|) {wide} [wide] (plate|strip|sheet)"]).examples(&[("Head[HolePlot[Quantity[10, \"mm\"], Quantity[50, \"mm\"]]]", "Drawing")]),
    Entry::value("PulledSheet", "a thin flat sheet with its size or its corners, and for every side fixed, free or the stress that pulls there").formed(sheet::formed).read(sheet::read).only("~&fixed|~&clamped|~&welded|~&glued|~&slid").said(sheet::said).short(sheet::said)
        .samples(&[("sheet 100 x 50 mm, left side fixed, right side pulled with 10 MPa", sheet!())]),
    Entry::run("SheetStress[sheet: PulledSheet, at: PlatePlace = \"middle\"] -> List", "the stress at a place of a flat sheet that is held and pulled at its sides", Machine, sheet::stress).cite(SHEET).cards(&[("The whole sheet", "SheetPlot[sheet]")])
        .ask(&[concat!(what!(), "stress (in|at) {at} (of|in|on) (a|an|the|) {sheet}"), concat!(what!(), "(stress|stresses|plane stress) (of|in|for) (a|an|the|) {sheet}"), "{sheet} stress (in|at) {at}"])
        .examples(&[("stress in the middle of a sheet 100 x 50 mm, left side fixed, right side pulled with 10 MPa", concat!("SheetStress[", sheet!(), "]")), (concat!("SheetStress[", sheet!(), ", {Quantity[0, \"mm\"], Quantity[0, \"mm\"]}]"), "refused no limit")]),
    Entry::run("SheetMovement[sheet: PulledSheet, at: PlatePlace = \"middle\"] -> List", "how far a place of a flat sheet moves that is held and pulled at its sides", Machine, sheet::movement).cite(SHEET).cards(&[("The whole sheet", "SheetPlot[sheet]")])
        .ask(&[concat!(what!(), "(movement|displacement|deflection) (in|at|of) {at} (of|in|on) (a|an|the|) {sheet}")])
        .examples(&[(concat!("SheetMovement[", sheet!(), "]"), "refused how stiff")]),
    Entry::run("SheetPlot[sheet: PulledSheet] -> Drawing", "a sheet in colours with lines of equal stress; corners without a limit are marked", Machine, sheet::plot).cite(SHEET)
        .ask(&["(draw|plot|show|show me|picture of|map of) (the|) (stress|stresses) (of|in|on) (a|an|the|) {sheet}"]).examples(&[(concat!("Head[SheetPlot[", sheet!(), "]]"), "Drawing")]),
    // ---------- not yet ----------
    Entry::planned("PartialDifferentialSolve[equation: Text] -> Any", "partial differential equations of any form. The heat equation and the wave equation on a line with both ends at 0 are solved, such as u_t = u_xx, u(0,t) = u(1,t) = 0, u(x,0) = x(1-x), and so is Laplace's equation as the temperature of a plate").ask(&["(heat equation|wave equation|laplace equation|partial differential equation|pde) {equation}"]),
    Entry::planned("SolidStress[solid: Any] -> Any", "stress and heat in solids in space; plates, sheets, bars and beams can be worked out"),
    Entry::planned("CoolingInAir[body: HeatBody] -> Time", "how a thick body cools in air, which takes heat from its surface only slowly; a thin one follows Newton's law of cooling, which can be asked for"),
]);
