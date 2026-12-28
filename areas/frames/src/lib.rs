//! Sections, beams on many supports, trusses and frames: the forces, moments and movements of a system that is given.
//!
//! Typical questions: second moment of area of a T section 100 x 80 x 10 mm | continuous beam 2 spans of 5 m with 10 kN/m |
//! beam 6 m long supports at 0 and 4 m 2 kN at the end | truss A(0,0) B(4,0) C(2,3) bars AB BC AC pin A roller B 10 kN down at C |
//! portal frame 6 m wide 4 m high with 10 kN/m on the beam
//! Truth: SymPy 1.14 for sections, beams on three supports and frames; every system is worked out in two ways that share
//! nothing, and beams with two supports agree with `engineering`
//! Traps: too few bars; a thickness that nobody gave; the side on which a moment stretches; supports that have to pull;
//! nothing here says whether something holds, and no table of a standard is copied
//! Later: buckling of frames, frames in space, vibration, sizes of rolled beams from a free source
#![forbid(unsafe_code)]
use quod_area::{Area, Basis::Exact, Basis::Machine, Entry};
mod beam;
mod read;
mod shape;
mod solve;
mod system;

macro_rules! what { () => { "[(what is|what's|what are|calculate|compute|find|work out|determine|show|give me)] [the] " } }
const SYMPY: &str = "Green's theorem along the sides of the shape; compared with SymPy 1.14";
const TWICE: &str = "The balance of forces with the least energy, and the stiffness of the bars: two ways that have to agree; examples compared with SymPy 1.14";
const BEAMS: &str = "Euler and Bernoulli: E I y'''' = q, integrated in fractions, and once more as a frame with machine numbers; compared with SymPy 1.14";
const NONE: &str = "No design approval.";
const ENGINEER: &str = "a structural engineer";
const T100: &str = "{\"T\", Quantity[100, \"mm\"], Quantity[80, \"mm\"], Quantity[10, \"mm\"], Quantity[10, \"mm\"]}";
const TRI: &str = "Truss[{{\"A\", 0, 0}, {\"B\", 4, 0}, {\"C\", 2, 3/2}}, {{\"A\", \"B\"}, {\"B\", \"C\"}, {\"A\", \"C\"}}, {{\"A\", \"pin\"}, {\"B\", \"roller\"}}, {{\"C\", Quantity[12, \"kN\"], \"down\"}}]";
const PORTAL: &str = "PlaneFrame[{{\"A\", 0, 0}, {\"B\", 0, 4}, {\"C\", 6, 4}, {\"D\", 6, 0}}, {{\"A\", \"B\"}, {\"B\", \"C\"}, {\"C\", \"D\"}}, {{\"A\", \"fixed\"}, {\"D\", \"fixed\"}}, {{{\"B\", \"C\"}, Quantity[10, \"kN/m\"], \"down\"}}]";
const TWO: &str = "SpanBeam[Quantity[10, \"m\"], {{Quantity[0, \"m\"], \"support\"}, {Quantity[5, \"m\"], \"support\"}, {Quantity[10, \"m\"], \"support\"}}, {{\"spread\", Quantity[8, \"kN/m\"], Quantity[0, \"m\"], Quantity[10, \"m\"]}}]";

pub const AREA: Area = Area::new("frames", "Sections, trusses and frames", &[
    // ---------- sections ----------
    Entry::kind("BuiltShape", "a cross-section that is no plain one: T, L, U, Z, a cross, an I with unequal flanges, a triangle, an ellipse, or its corners", shape::is_any).read(shape::read).only("~&mm|~&cm|~&in|~&m").said(shape::said).short(shape::said)
        .samples(&[("T 100 x 80 x 10 mm", T100), ("angle 100 x 50 x 8 mm", "{\"L\", Quantity[100, \"mm\"], Quantity[50, \"mm\"], Quantity[8, \"mm\"]}"), ("triangle base 60 mm height 90 mm", "{\"triangle\", Quantity[60, \"mm\"], Quantity[90, \"mm\"]}")]),
    Entry::kind("AnyShape", "a cross-section: a rectangle, a circle, a pipe, a box, an I, a T, an L and more", shape::is_any).read(shape::read_any).only("~&mm|~&cm|~&in|~&m").said(shape::said).short(shape::said)
        .samples(&[("rectangle 50 x 100 mm", "{\"rectangle\", Quantity[50, \"mm\"], Quantity[100, \"mm\"]}"), ("I 200 x 100 x 6 x 9 mm", "{\"I\", Quantity[200, \"mm\"], Quantity[100, \"mm\"], Quantity[6, \"mm\"], Quantity[9, \"mm\"]}")]),
    Entry::kind("ShapeEdge", "an edge of a shape: the base, the top, the left or the right edge", shape::is_edge).read(shape::read_edge).samples(&[("base", "\"bottom\""), ("left edge", "\"left\"")]),
    Entry::run("ShapeProperties[shape: BuiltShape] -> List", "area, centre, second moments of area and section moduli of a cross-section", Machine, shape::properties).cite(SYMPY).taken(NONE).cards(&[("The shape", "ShapePlot[shape]")])
        .ask(&[concat!(what!(), "(section properties|properties|cross section properties|cross-section properties|area and moment of inertia) (of|for) (a|an|the|) {shape}"), "{shape} (section properties|properties)"])
        .examples(&[("section properties of a T 100 x 80 x 10 mm", concat!("ShapeProperties[", "{\"T\", Quantity[100, \"mm\"], Quantity[80, \"mm\"], Quantity[10, \"mm\"], Quantity[10, \"mm\"]}", "]")), ("properties of an L section 100 x 50 x 8 mm", "ShapeProperties[{\"L\", Quantity[100, \"mm\"], Quantity[50, \"mm\"], Quantity[8, \"mm\"]}]")]),
    Entry::run("ShapeSecondMoment[shape: BuiltShape] -> SecondMomentOfArea", "how a cross-section of any shape resists bending: the second moment of area", Exact, shape::second).cite(SYMPY).taken(NONE).cards(&[("The shape", "ShapePlot[shape]"), ("More about it", "ShapeProperties[shape]")])
        .ask(&[concat!(what!(), "(second moment of area|second moment|area moment of inertia|moment of inertia|2nd moment of area|inertia) (of|for|) (a|an|the|) {shape}"), "{shape} (second moment of area|moment of inertia)"])
        .examples(&[("second moment of area of a triangle base 60 mm height 90 mm", "Quantity[243/2, \"cm^4\"]"), ("moment of inertia of an I section 200 x 100", "refused thickness is missing")]),
    Entry::run("SecondMomentAbout[shape: AnyShape, edge: ShapeEdge = \"bottom\"] -> SecondMomentOfArea", "the second moment of area about an edge instead of the centre, by the theorem of Steiner", Exact, shape::about).cite(SYMPY).taken(NONE).cards(&[("The shape", "ShapePlot[shape]")])
        .ask(&[concat!(what!(), "(second moment of area|second moment|area moment of inertia|moment of inertia) (of|for|) (a|an|the|) {shape} (about|around) (its|the|) {edge}")])
        .examples(&[("moment of inertia of a rectangle 50 x 100 mm about its base", "Quantity[5000/3, \"cm^4\"]")]),
    Entry::run("ShapeCentre[shape: AnyShape] -> List", "where the centre of a cross-section lies", Exact, shape::centre).cite(SYMPY).taken(NONE).cards(&[("The shape", "ShapePlot[shape]")])
        .ask(&[concat!(what!(), "(centroid|centre of gravity|center of gravity|centre|center|neutral axis|centre of area) (of|for|in) (a|an|the|) {shape}"), "where is the (centroid|centre|center|neutral axis) of (a|an|the|) {shape}"])
        .examples(&[("centroid of a T section 100 x 80 x 10 mm", "{\"from the left\" -> Quantity[40, \"mm\"], \"above the bottom\" -> Quantity[13706/200, \"mm\"]}")]),
    Entry::run("PlasticModulus[shape: AnyShape] -> List", "the section modulus when the whole cross-section has given way, and how much more that is than the elastic one", Machine, shape::plastic).cite("The line that halves the area, and the first moments of the two halves; compared with SymPy 1.14").taken(NONE).cards(&[("The shape", "ShapePlot[shape]")])
        .ask(&[concat!(what!(), "(plastic modulus|plastic section modulus|shape factor|plastic moment of resistance) (of|for) (a|an|the|) {shape}")])
        .examples(&[("plastic section modulus of a rectangle 50 x 120 mm", "{\"plastic section modulus\" -> Quantity[180, \"cm^3\"], \"elastic section modulus\" -> Quantity[120, \"cm^3\"], \"shape factor\" -> 3/2}")]),
    Entry::run("ShapePlot[shape: AnyShape] -> Drawing", "a picture of a cross-section with its centre", Exact, shape::plot).cite("definition").taken(NONE)
        .ask(&["(draw|plot|picture of|sketch) (a|an|the|) (section|cross section|cross-section|) [of] {shape}"]).examples(&[(concat!("Head[ShapePlot[", "{\"T\", Quantity[100, \"mm\"], Quantity[80, \"mm\"], Quantity[10, \"mm\"], Quantity[10, \"mm\"]}", "]]"), "Drawing")]),
    Entry::run("ShapeCorners[shape: AnyShape] -> List", "the corners of the outline of a cross-section with straight sides, one after the other", Machine, shape::walk).cite("definition").taken(NONE)
        .examples(&[("Length[ShapeCorners[{\"T\", Quantity[100, \"mm\"], Quantity[80, \"mm\"], Quantity[10, \"mm\"], Quantity[10, \"mm\"]}]]", "8")]),
    // ---------- beams on many supports ----------
    Entry::value("SpanBeam", "a straight beam with its supports at any places: the length, the supports and the loads").formed(beam::formed).read(beam::read).only("~&span|~&support|~&beam").said(beam::said).short(beam::said)
        .samples(&[("2 spans of 5 m with 8 kN/m", TWO), ("beam 6 m long supports at 0 and 4 m with 2 kN at the end", "SpanBeam[Quantity[6, \"m\"], {{Quantity[0, \"m\"], \"support\"}, {Quantity[4, \"m\"], \"support\"}}, {{\"force\", Quantity[2, \"kN\"], Quantity[6, \"m\"]}}]")]),
    Entry::run("SpanAnalysis[beam: SpanBeam] -> List", "the forces of the supports, the largest moments and the bending of a beam on any number of supports", Machine, beam::analysis).cite(BEAMS).cards(&[("Shear force and moment", "SpanPlot[beam]")])
        .ask(&["(analyse|analyze|analysis of|calculate|solve|work out|) (a|an|the|) [(continuous|overhanging|multi-span|multispan)] {beam}", concat!(what!(), "(reactions|support reactions|reaction forces|support forces|forces at the supports|load on each support|forces on the supports) (of|for|in|on) (a|an|the|) [(continuous|overhanging)] {beam}")])
        .examples(&[("continuous beam 2 spans of 5 m with 8 kN/m", "SpanAnalysis[SpanBeam[Quantity[10, \"m\"], {{Quantity[0, \"m\"], \"support\"}, {Quantity[5, \"m\"], \"support\"}, {Quantity[10, \"m\"], \"support\"}}, {{\"spread\", Quantity[8, \"kN/m\"], Quantity[0, \"m\"], Quantity[10, \"m\"]}}]]")]),
    Entry::run("SpanMoments[beam: SpanBeam] -> List", "the largest bending moments and shear force of a beam on any number of supports", Machine, beam::moments).cite(BEAMS).cards(&[("Shear force and moment", "SpanPlot[beam]")])
        .ask(&[concat!(what!(), "[(max|maximum|largest)] (bending moment|moment|moments|bending moments|shear force) (of|for|in) (a|an|the|) [(continuous|overhanging)] {beam}")])
        .examples(&[("maximum moment in a continuous beam with spans 4 m and 6 m and 10 kN/m", "SpanMoments[SpanBeam[Quantity[10, \"m\"], {{Quantity[0, \"m\"], \"support\"}, {Quantity[4, \"m\"], \"support\"}, {Quantity[10, \"m\"], \"support\"}}, {{\"spread\", Quantity[10, \"kN/m\"], Quantity[0, \"m\"], Quantity[10, \"m\"]}}]]")]),
    Entry::run("SpanDeflection[beam: SpanBeam] -> List", "how far a beam on any number of supports bends", Machine, beam::deflection).cite(BEAMS).cards(&[("Shear force and moment", "SpanPlot[beam]")])
        .ask(&[concat!(what!(), "[(max|maximum|largest)] (deflection|sag|bending) (of|for|in) (a|an|the|) [(continuous|overhanging)] {beam}")])
        .examples(&[("deflection of a beam 6 m long supports at 0 and 4 m with 2 kN at the end E = 210 GPa I = 1000 cm^4", "SpanDeflection[SpanBeam[Quantity[6, \"m\"], {{Quantity[0, \"m\"], \"support\"}, {Quantity[4, \"m\"], \"support\"}}, {{\"force\", Quantity[2, \"kN\"], Quantity[6, \"m\"]}}, {\"E\" -> Quantity[210, \"GPa\"], \"I\" -> Quantity[1000, \"cm^4\"]}]]")]),
    Entry::run("SpanAt[beam: SpanBeam, place: Length] -> List", "bending moment and shear force of a beam at one place", Machine, beam::at_place).cite(BEAMS).cards(&[("Shear force and moment", "SpanPlot[beam]")])
        .examples(&[("SpanAt[SpanBeam[Quantity[10, \"m\"], {{Quantity[0, \"m\"], \"support\"}, {Quantity[5, \"m\"], \"support\"}, {Quantity[10, \"m\"], \"support\"}}, {{\"spread\", Quantity[8, \"kN/m\"], Quantity[0, \"m\"], Quantity[10, \"m\"]}}], Quantity[5, \"m\"]]", "{\"bending moment, stretched above\" -> Quantity[25, \"kN*m\"], \"shear force just before\" -> Quantity[-25, \"kN\"], \"shear force just behind\" -> Quantity[25, \"kN\"]}")]),
    Entry::run("SpanPlot[beam: SpanBeam] -> Drawing", "a beam with its supports and loads, and below it the shear force and the bending moment", Machine, beam::plot).cite(BEAMS).taken(NONE)
        .ask(&["(shear and moment diagram|shear and bending moment diagram|shear force diagram|bending moment diagram|moment diagram|shear diagram|draw|plot|picture|diagram) (of|for|) (a|an|the|) [(continuous|overhanging)] {beam}"])
        .examples(&[("moment diagram of a continuous beam 2 spans of 5 m with 8 kN/m", "SpanPlot[SpanBeam[Quantity[10, \"m\"], {{Quantity[0, \"m\"], \"support\"}, {Quantity[5, \"m\"], \"support\"}, {Quantity[10, \"m\"], \"support\"}}, {{\"spread\", Quantity[8, \"kN/m\"], Quantity[0, \"m\"], Quantity[10, \"m\"]}}]]")]),
    // ---------- trusses ----------
    Entry::value("Truss", "bars that turn freely at their joints: the joints with their places in metres, the bars, the supports and the loads").formed(system::is_truss).read(system::read_truss).only("~&(&bar|~&truss").said(system::said).short(system::short)
        .samples(&[("A(0,0) B(4,0) C(2,1.5) bars AB BC AC pin A roller B 12 kN down at C", TRI), ("triangular truss 4 m wide 1.5 m high 12 kN at the top", "Truss[{{\"A\", 0, 0}, {\"B\", 4, 0}, {\"C\", 2, 3/2}}, {{\"A\", \"C\"}, {\"B\", \"C\"}, {\"A\", \"B\"}}, {{\"A\", \"pin\"}, {\"B\", \"roller\"}}, {{\"C\", Quantity[12, \"kN\"], \"down\"}}]")]),
    Entry::run("TrussForces[truss: Truss] -> List", "the force in every bar of a truss, whether it is pulled or pushed, and the forces of the supports", Machine, system::truss_forces).cite(TWICE).cards(&[("The truss", "TrussPlot[truss]")])
        .ask(&[concat!(what!(), "(forces|bar forces|member forces|force in each bar|forces in each member|force in every bar|axial forces|forces in the bars|forces in the members) (in|of|for) (a|an|the|this|) {truss}"), "(analyse|analyze|analysis of|solve|calculate|) (a|an|the|this|) [truss] {truss}"])
        .examples(&[("forces in a triangular truss 4 m wide 1.5 m high with 12 kN at the top", "{\"AC, pushed\" -> Quantity[10, \"kN\"], \"BC, pushed\" -> Quantity[10, \"kN\"], \"AB, pulled\" -> Quantity[8, \"kN\"], \"support A, upwards\" -> Quantity[6, \"kN\"], \"support A, to the right\" -> Quantity[0, \"kN\"], \"support B, upwards\" -> Quantity[6, \"kN\"]}"),
            ("truss A(0,0) B(3,0) C(3,3) D(0,3) bars AB BC CD DA pin A roller B 5 kN right at D", "refused not stable")]),
    Entry::run("BarForce[truss: Truss, bar: Text] -> List", "the force in one bar of a truss", Machine, system::bar_force).cite(TWICE).cards(&[("The truss", "TrussPlot[truss]")])
        .examples(&[(concat!("BarForce[Truss[{{\"A\", 0, 0}, {\"B\", 4, 0}, {\"C\", 2, 3/2}}, {{\"A\", \"B\"}, {\"B\", \"C\"}, {\"A\", \"C\"}}, {{\"A\", \"pin\"}, {\"B\", \"roller\"}}, {{\"C\", Quantity[12, \"kN\"], \"down\"}}]", ", \"AB\"]"), "{\"AB, pulled\" -> Quantity[8, \"kN\"]}")]),
    Entry::run("TrussPlot[truss: Truss] -> Drawing", "a truss with the force in every bar: plus where it is pulled, minus where it is pushed", Machine, system::truss_plot).cite(TWICE).taken(NONE)
        .ask(&["(draw|plot|picture of|sketch|diagram of) (a|an|the|this|) {truss}"]).examples(&[(concat!("Head[TrussPlot[", "Truss[{{\"A\", 0, 0}, {\"B\", 4, 0}, {\"C\", 2, 3/2}}, {{\"A\", \"B\"}, {\"B\", \"C\"}, {\"A\", \"C\"}}, {{\"A\", \"pin\"}, {\"B\", \"roller\"}}, {{\"C\", Quantity[12, \"kN\"], \"down\"}}]", "]]"), "Drawing")]),
    Entry::kind("BarSystem", "a truss or a frame", |e| system::is_truss(e) || system::is_frame(e)).said(system::said).samples(&[("", TRI)]),
    Entry::run("StableQ[system: BarSystem] -> Truth", "does a truss or a frame have enough bars and supports, so that it cannot move?", Machine, system::stable).cite("A movement that needs no force is a null vector of the equations of balance")
        .examples(&[(concat!("StableQ[Truss[{{\"A\", 0, 0}, {\"B\", 4, 0}, {\"C\", 2, 3/2}}, {{\"A\", \"B\"}, {\"B\", \"C\"}, {\"A\", \"C\"}}, {{\"A\", \"pin\"}, {\"B\", \"roller\"}}, {{\"C\", Quantity[12, \"kN\"], \"down\"}}]", "]"), "True"),
            ("StableQ[Truss[{{\"A\", 0, 0}, {\"B\", 3, 0}, {\"C\", 3, 3}, {\"D\", 0, 3}}, {{\"A\", \"B\"}, {\"B\", \"C\"}, {\"C\", \"D\"}, {\"D\", \"A\"}}, {{\"A\", \"pin\"}, {\"B\", \"roller\"}}, {}]]", "False")]),
    // ---------- frames ----------
    Entry::value("PlaneFrame", "bars with stiff corners in one plane: the joints with their places in metres, the bars, the supports and the loads").formed(system::is_frame).read(system::read_frame).only("~&(&bar|~&frame").said(system::said).short(system::short)
        .samples(&[("portal frame 6 m wide 4 m high with 10 kN/m on the beam and fixed feet", PORTAL), ("A(0,0) B(0,4) C(6,4) D(6,0) bars AB BC CD fixed A D 10 kN/m on BC", PORTAL)]),
    Entry::run("FrameAnalysis[frame: PlaneFrame] -> List", "the largest moment and forces in a frame with stiff corners, and what its supports have to give", Machine, system::analysis).cite(TWICE).cards(&[("Bending moment", "FramePlot[frame, \"moment\"]"), ("Shear force", "FramePlot[frame, \"shear\"]"), ("Force along the bars", "FramePlot[frame, \"axial\"]"), ("How it bends", "FramePlot[frame, \"bent\"]")])
        .ask(&["(analyse|analyze|analysis of|solve|calculate|) (a|an|the|this|) [(frame|plane frame)] {frame}", concat!(what!(), "[(max|maximum|largest)] (moments|bending moment|moment|bending moments|forces|reactions|support reactions|deflection) (in|of|for) (a|an|the|this|) {frame}")])
        .examples(&[("portal frame 6 m wide 4 m high with 10 kN/m on the beam and fixed feet", concat!("FrameAnalysis[", "PlaneFrame[{{\"A\", 0, 0}, {\"B\", 0, 4}, {\"C\", 6, 4}, {\"D\", 6, 0}}, {{\"A\", \"B\"}, {\"B\", \"C\"}, {\"C\", \"D\"}}, {{\"A\", \"fixed\"}, {\"D\", \"fixed\"}}, {{{\"B\", \"C\"}, Quantity[10, \"kN/m\"], \"down\"}}]", "]"))]),
    Entry::kind("FramePicture", "what a picture of a frame shows: the bending moment, the shear force, the axial force, or how it bends", system::is_what).read(system::read_what).samples(&[("bending moment", "\"moment\""), ("shear force", "\"shear\"")]),
    Entry::run("SupportForces[system: BarSystem] -> List", "what the supports of a truss or a frame have to give", Machine, system::supports).cite(TWICE)
        .examples(&[(concat!("SupportForces[Truss[{{\"A\", 0, 0}, {\"B\", 4, 0}, {\"C\", 2, 3/2}}, {{\"A\", \"B\"}, {\"B\", \"C\"}, {\"A\", \"C\"}}, {{\"A\", \"pin\"}, {\"B\", \"roller\"}}, {{\"C\", Quantity[12, \"kN\"], \"down\"}}]", "][[1]]"), "\"support A, upwards\" -> Quantity[6, \"kN\"]")]),
    Entry::run("FramePlot[frame: PlaneFrame, what: FramePicture = \"moment\"] -> Drawing", "a frame with the line of its bending moment, its shear force or its axial force, or how it bends", Machine, system::frame_plot).cite(TWICE).taken(NONE)
        .ask(&["(draw|plot|show|show me|sketch) (the|) {what} (diagram|) (of|in|for) (a|an|the|this|) {frame}", "{what} diagram (of|for) (a|an|the|this|) {frame}", "(draw|plot|picture of|sketch) (a|an|the|this|) {frame}"])
        .examples(&[("bending moment diagram of a portal frame 6 m wide 4 m high with 10 kN/m on the beam and fixed feet", concat!("FramePlot[", "PlaneFrame[{{\"A\", 0, 0}, {\"B\", 0, 4}, {\"C\", 6, 4}, {\"D\", 6, 0}}, {{\"A\", \"B\"}, {\"B\", \"C\"}, {\"C\", \"D\"}}, {{\"A\", \"fixed\"}, {\"D\", \"fixed\"}}, {{{\"B\", \"C\"}, Quantity[10, \"kN/m\"], \"down\"}}]", ", \"moment\"]"))]),
    // ---------- what stays with people ----------
    Entry::planned("LightestSection[load: Any] -> Any", "which beam or section is the lightest that carries a load: that depends on the code of the country, on buckling, joints and safety factors, and an engineer has to choose it. The moments and forces of a given beam can be worked out here").expert(ENGINEER)
        .ask(&["(lightest|smallest|cheapest|best|right) (beam|section|girder|steel beam|i beam|i-beam|profile|joist) (for|to carry|that carries|to hold|to span) {load}", "(what|which) size (beam|steel beam|i beam|i-beam|girder|joist|header|lintel) (do i need|is needed|for|to span|to carry) {load}"]),
    Entry::planned("StrongEnough[beam: Any] -> Truth", "whether a beam, a truss or a frame is strong enough: nobody can say that from a few numbers, and an engineer has to answer for it. The moments, forces and deflections of a given one can be worked out here").expert(ENGINEER)
        .ask(&["(is|will|would) (my|a|an|the|this) (beam|truss|frame|girder|roof truss|steel beam|shelf|joist|floor|balcony) {beam} (strong enough|safe|hold|ok)", "(is|will|would) {beam} (strong enough|hold up)"]),
    Entry::planned("AllowedLoad[beam: Any] -> Force", "how much a beam, a truss or a frame may carry: that is a verdict about safety, which depends on the code of the country, on buckling, joints and safety factors, and an engineer has to give it").expert(ENGINEER)
        .ask(&["(how much|how much weight|what load|what weight) (can|may|will|could) (a|an|my|the|this) (beam|truss|frame|girder|steel beam|i beam|joist|roof truss) {beam} (carry|hold|bear|support|take)", "(allowed load|allowable load|load capacity|max load|maximum load|permissible load) (of|for) (a|an|my|the) (beam|truss|frame|girder|steel beam|i beam|joist) {beam}"]),
    Entry::planned("RolledSection[name: Any] -> List", "the sizes of rolled beams such as IPE 200, HEB 160 or W8x31: no table of them that may be passed on freely has been found yet. Type the sizes from the table of the maker, such as I 200 x 100 x 5.6 x 8.5 mm")
        .ask(&["(ipe|hea|heb|hem|upn|ub|uc|ipn) {name}", "(properties|dimensions|size|weight|moment of inertia|second moment of area) of (a|an|) (ipe|hea|heb|hem|upn|ub|uc|ipn) {name}"]),
    Entry::planned("FrameBuckling[frame: PlaneFrame] -> Number", "at which multiple of its loads a frame buckles; a single column can be asked for already"),
    Entry::planned("FrameVibration[frame: PlaneFrame] -> List", "how fast a truss or a frame vibrates by itself"),
]);
