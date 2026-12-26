//! Circuits as values: parts between nodes, written as short text, as a netlist or in words, with all voltages and currents,
//! equivalents, transfer functions, sine waves, switching on, simple diodes and transistors, and a diagram.
//!
//! Typical questions: V1 in 0 12V; R1 in out 10k; R2 out 0 4.7k | current through R3 if 12 V across 4 ohm + (6 ohm || 3 ohm) |
//! transfer function of an rc low pass | thevenin equivalent at b | draw the circuit ... | delta to wye 12 18 6 ohm
//! Truth: worked circuits of Kuphaldt's Lessons in Electric Circuits, which were solved with SPICE; the equations of the nodes
//! against those of the loops; the power that is given against that which is taken; 400 random circuits against SymPy
//! Traps: floating nodes and rings of sources are named and not solved; a current has a direction, which is said; circuits with
//! diodes can settle in several ways, and all are found; M beside ohms is a million here and a thousandth in SPICE
//! Low voltages and learning only: wires in houses belong to an electrician
//! Later: real models of parts, any wave in time, noise, field-effect transistors, digital circuits
#![forbid(unsafe_code)]
use quod_area::Basis::{Exact, Machine};
use quod_area::{Area, Entry};
mod draw;
mod known;
mod letters;
mod net;
mod read;
mod work;

const SPICE: &str = "T. R. Kuphaldt, Lessons In Electric Circuits, volume I, chapter 10, whose circuits were solved with SPICE; read on 2026-12-26";
const SEMI: &str = "T. R. Kuphaldt, Lessons In Electric Circuits, volume III, chapter 4: 0.7 V between base and emitter, current gain 100; read on 2026-12-26";
const SYMPY: &str = "The laws of Kirchhoff at every node; compared with SymPy 1.14";
const SIGNS: &str = "IEC 60617, graphical symbols for diagrams";

/// A circuit with the words before it.
macro_rules! c { () => { "[(in|for|of|with|if|when|given|on|from)] [(the|this|a|an)] [(circuit|following circuit|network|netlist)] [(with|of)] {circuit}" } }
/// First the plain wording, which "Read as" shows, then the others.
macro_rules! get { ($plain:literal, $more:literal $(, $also:expr)*) => { &[concat!($plain, " in {circuit}"), concat!("[(what is|what's|find|calculate|compute|determine|give me)] [the] ", $more, " & ", c!()) $(, $also)*] } }

pub const AREA: Area = Area::new("circuits", "Circuits", &[
    // ---------- kinds ----------
    Entry::value("Circuit", "a circuit: parts between nodes, V1 in 0 12V; R1 in out 10k; R2 out 0 4.7k, or 12 V across 4 ohm + (6 ohm || 3 ohm)").read(read::circuit).only(";|\r|r~|c~|l~|v~|i~|d~|q~|u~|battery|volt|supply|source|~v|~ v|~mv|~ mv|~kv|~ kv|~a|~ a|amp|~ma|~ ma|~k|~ k|ohm|ω|Ω").said(read::said).formed(net::formed).short(read::said)
        .samples(&[("V1 in 0 12V; R1 in out 10k; R2 out 0 4.7k", "Circuit[{{\"V1\", {\"in\", \"0\"}, Quantity[12, \"V\"]}, {\"R1\", {\"in\", \"out\"}, Quantity[10, \"kohm\"]}, {\"R2\", {\"out\", \"0\"}, Quantity[47/10, \"kohm\"]}}]"),
            ("12 V across 4 ohm + (6 ohm || 3 ohm)", "Circuit[{{\"V1\", {\"in\", \"0\"}, Quantity[12, \"V\"]}, {\"R1\", {\"in\", \"a\"}, Quantity[4, \"ohm\"]}, {\"R2\", {\"a\", \"0\"}, Quantity[6, \"ohm\"]}, {\"R3\", {\"a\", \"0\"}, Quantity[3, \"ohm\"]}}]")])
        .cards(&[("Voltages and currents", "CircuitReport[#]"), ("Diagram", "CircuitDiagram[#]")]),
    Entry::kind("CircuitName", "a circuit with a name: rc low pass, wheatstone bridge, inverting amplifier", known::is).read(known::read).names(known::names).samples(&[("rc low pass", "\"rc low pass\""), ("inverting amplifier", "\"inverting amplifier\"")]).becomes(&[("Circuit", "NamedCircuit[#]")]),
    Entry::kind("CircuitPart", "a part of a circuit: R2, the 6 ohm resistor, the battery", read::is_chosen).read(read::chosen).samples(&[("R1", "\"R1\""), ("R2", "\"R2\"")]),
    Entry::kind("CircuitNode", "a node of a circuit: out, node 2, ground", |e| e.as_str().is_some_and(|t| !t.is_empty())).read(read::spot).samples(&[("in", "\"in\""), ("ground", "\"0\"")]),
    // ---------- circuits ----------
    Entry::run("Circuit[text: Any] -> Circuit", "a circuit from its text: a part on each line or between semicolons, with its name, its nodes and its value, as in SPICE", Exact, work::read_text).cite("The names of parts and the order of nodes are those of SPICE")
        .examples(&[("Circuit[\"V1 1 0 9V; R1 1 2 1k; D1 2 0 led 2V\"]", "Circuit[{{\"V1\", {\"1\", \"0\"}, Quantity[9, \"V\"]}, {\"R1\", {\"1\", \"2\"}, Quantity[1, \"kohm\"]}, {\"D1\", {\"2\", \"0\"}, Quantity[2, \"V\"]}}]"), ("Circuit[\"hello\"]", "refused Write each part with its name")]),
    Entry::run("NamedCircuit[name: CircuitName] -> Circuit", "a well-known circuit with letters for its parts, and what it is for", Exact, known::circuit).cite(SYMPY).cards(&[("Diagram", "CircuitDiagram[#]"), ("Voltages", "NodeVoltages[#]")])
        .ask(&["{name} circuit", "(what is|explain|show|show me) [(a|an|the)] {name} [circuit]", "how (does|do) [(a|an|the)] {name} [circuit] work", "what (does|is) [(a|an|the)] {name} [circuit] (do|for|used for|good for)", "(circuit|parts) (of|for) [(a|an|the)] {name}"])
        .examples(&[("how does a wheatstone bridge work", "NamedCircuit[\"wheatstone bridge\"]"), ("explain the inverting amplifier", "NamedCircuit[\"inverting amplifier\"]"), ("NamedCircuit[\"rc low pass\"][[1, 3]]", "{\"C1\", {\"out\", \"0\"}, C}")]),
    Entry::run("CircuitDiagram[circuit: Circuit] -> Drawing", "the diagram of a circuit, with the voltage at every node if all parts have numbers", Exact, draw::picture).cite(SIGNS)
        .ask(&["circuit diagram of {circuit}", "(draw|draw me|sketch|show|plot) [(the|a|an)] [(circuit|circuit diagram|schematic|diagram)] [(of|for|with)] [(the|a|an)] [circuit] {circuit}", "(circuit diagram|schematic|diagram|schematic diagram|drawing) (of|for|with) [(a|an|the)] [circuit] {circuit}", "{circuit} (circuit diagram|schematic|schematic diagram|diagram)"])
        .examples(&[("draw the circuit V1 in 0 12V; R1 in out 10k; R2 out 0 4.7k", "CircuitDiagram[Circuit[\"V1 in 0 12V; R1 in out 10k; R2 out 0 4.7k\"]]"), ("Head[CircuitDiagram[NamedCircuit[\"sallen-key low pass\"]]]", "Drawing"), ("circuit diagram of a wheatstone bridge", "CircuitDiagram[NamedCircuit[\"wheatstone bridge\"]]")]),
    Entry::run("ChangePart[circuit: Circuit, part: CircuitPart, value: Any] -> Circuit", "the same circuit with another value for one part", Exact, work::change).cite("definition")
        .examples(&[("NodeVoltage[ChangePart[Circuit[\"V1 in 0 12V; R1 in out 1k; R2 out 0 1k\"], \"R2\", Quantity[3, \"kohm\"]], \"out\"]", "Quantity[9, \"V\"]"), ("ChangePart[Circuit[\"V1 in 0 12V; R1 in 0 1k\"], \"R1\", Quantity[3, \"V\"]]", "refused no value for R1")]),
    Entry::run("CircuitNetlist[circuit: Circuit] -> Text", "a circuit as a netlist for SPICE", Exact, work::netlist).cite("The form of a SPICE netlist: name, nodes, value").ask(&["netlist of {circuit}", "(netlist|spice netlist|spice|spice code) (of|for) [(a|an|the)] [circuit] {circuit}", "(convert|export|write|turn) {circuit} (to|as|into|in) [a] (netlist|spice netlist|spice)"])
        .examples(&[("CircuitNetlist[Circuit[\"V1 in 0 12V; R1 in 0 4k7\"]]", "\"* written by Quod\\nV1 in 0 DC 12\\nR1 in 0 4700\\n.op\\n.end\"")]),
    // ---------- voltages and currents ----------
    Entry::run("CircuitReport[circuit: Circuit] -> Grid", "voltage, current and power of every part of a circuit at rest", Exact, work::report).pasted(read::pasted).cite(SPICE).cards(&[("Diagram", "CircuitDiagram[circuit]"), ("Equations", "NodeEquations[circuit]")])
        .ask(&["solve the circuit {circuit}", "(solve|analyze|analyse|calculate|work out) [(the|this)] [(circuit|network|netlist)] {circuit}", "simulate [(the|this)] (circuit|network|netlist) {circuit}", concat!("(all|find all|calculate all|find the|calculate the|the|) (currents|voltages and currents|currents and voltages|voltages and the currents|branch currents) [(everywhere|in all parts)] & ", c!()), "(what happens|what flows) (in|if) [the] [circuit] {circuit}"])
        .examples(&[
            ("solve the circuit 12 V across 4 ohm + (6 ohm || 3 ohm)", "CircuitReport[Circuit[\"V1 in 0 12V; R1 in a 4ohm; R2 a 0 6ohm; R3 a 0 3ohm\"]]"),
            // Two batteries that work against each other: 20 V, 8 V and 1 V in the book
            ("CircuitReport[Circuit[\"V1 1 0 28V; V2 3 0 7V; R1 1 2 4ohm; R2 2 0 2ohm; R3 2 3 1ohm\"]][[1, {4, 5, 6}, {1, 3, 4}]]", "{{\"R1\", Quantity[20, \"V\"], Quantity[5, \"A\"]}, {\"R2\", Quantity[8, \"V\"], Quantity[4, \"A\"]}, {\"R3\", Quantity[1, \"V\"], Quantity[1, \"A\"]}}"),
            ("CircuitReport[Circuit[\"V1 a 0 9V; R1 a b 1k; C1 c 0 1uF; R2 c d 1k\"]]", "refused At rest a capacitor lets nothing through"),
            ("CircuitReport[Circuit[\"V1 a 0 9V; V2 a 0 5V; R1 a 0 1k\"]]", "refused short circuit"),
            ("CircuitReport[Circuit[\"V1 a 0 9V; R1 a 0 1k; R2 b c 1k\"]]", "refused floating"),
        ]),
    Entry::run("NodeVoltages[circuit: Circuit] -> List", "the voltage of every node against ground, as numbers or as formulas", Exact, work::node_voltages).cite(SPICE).cards(&[("Diagram", "CircuitDiagram[circuit]")])
        .ask(&["node voltages in {circuit}", concat!("(node voltages|all voltages|voltages|voltage at each node|voltages at all nodes|voltage at every node|all node voltages) & ", c!())])
        .laws(&["Length[NodeVoltages[circuit]] >= 1"])
        .examples(&[("node voltages of V1 1 0 24V; R1 1 2 150ohm; R2 1 3 50ohm; R3 2 3 100ohm; R4 2 0 300ohm; R5 3 0 250ohm", "{\"1\" -> Quantity[24, \"V\"], \"2\" -> Quantity[512/29, \"V\"], \"3\" -> Quantity[560/29, \"V\"]}"), ("NodeVoltages[NamedCircuit[\"voltage divider\"]]", "{\"in\" -> Vin, \"out\" -> R2*Vin/(R1 + R2)}")]),
    Entry::run("NodeVoltage[circuit: Circuit, node: CircuitNode = \"out\"] -> Any", "the voltage of one node against ground", Exact, work::between).cite(SPICE).cards(&[("Diagram", "CircuitDiagram[circuit]"), ("Equations", "NodeEquations[circuit]")])
        .ask(get!("voltage at {node}", "(voltage|potential|node voltage) (at|of) [the] [node] {node}", "[(what is|find|calculate)] [the] output voltage (of|for|in) [(a|an|the|this)] [circuit] {circuit}"))
        .examples(&[("voltage at out in V1 in 0 12V; R1 in out 10k; R2 out 0 4.7k", "Quantity[188/49, \"V\"]"), ("output voltage of an inverting amplifier", "-R2 Vin/R1"), ("NodeVoltage[NamedCircuit[\"inverting amplifier\"], \"out\"]", "-R2 Vin/R1"), ("NodeVoltage[NamedCircuit[\"non-inverting amplifier\"], \"out\"]", "(R1 Vin + R2 Vin)/R1"), ("NodeVoltage[NamedCircuit[\"voltage follower\"], \"out\"]", "Vin"),
            // Common emitter with 15 V, 5 kohm and a gain of 100, as in the book: 20 uA at the base make 2 mA
            ("NodeVoltage[Circuit[\"I1 0 1 20uA; Q1 2 1 0 npn 100; R1 3 2 5k; V1 3 0 15V\"], \"2\"]", "Quantity[5, \"V\"]"), ("NodeVoltage[Circuit[\"V1 1 0 9V; R1 1 0 1k\"], \"7\"]", "refused no node 7")]),
    Entry::run("VoltageBetween[circuit: Circuit, first: CircuitNode, second: CircuitNode] -> Any", "the voltage of one node against another", Exact, work::between).cite(SPICE).cards(&[("Diagram", "CircuitDiagram[circuit]")])
        .ask(get!("voltage between {first} and {second}", "(voltage|potential difference|voltage difference|voltage drop) (between|from) [(node|nodes)] {first} (and|to) [node] {second}")).laws(&["VoltageBetween[circuit, first, first] == Quantity[0, \"V\"]"])
        // v(1,2) = 4.706, v(1,3) = 5.294 and v(2,3) = 0.5882 in the book
        .examples(&[("voltage between 2 and 3 in V1 1 0 10V; R1 1 2 12ohm; R2 1 3 18ohm; R3 2 3 6ohm; R4 2 0 18ohm; R5 3 0 12ohm", "Quantity[10000/17, \"mV\"]"), ("VoltageBetween[NamedCircuit[\"wheatstone bridge\"], \"a\", \"b\"]", "(R2 R3 Vin - R1 R4 Vin)/(R1 R3 + R2 R3 + R1 R4 + R2 R4)")]),
    Entry::run("PartCurrent[circuit: Circuit, part: CircuitPart] -> Any", "the current through one part of a circuit, from its first node to its second", Exact, work::part_current).cite(SPICE).cards(&[("Diagram", "CircuitDiagram[circuit]"), ("All parts", "CircuitReport[circuit]")])
        .ask(get!("current through {part}", "(current|amps|amperage|branch current) (through|in|of|across|flowing through|that flows through) [(the|resistor)] {part}", concat!("(what current|how much current|which current|how many amps) (flows|flow|goes|go|runs|is flowing|passes) (through|in) [(the|resistor)] {part} & ", c!())))
        .examples(&[("current through R3 if 12 V across R1 = 4 ohm + (R2 = 6 ohm || R3 = 3 ohm)", "Quantity[4/3, \"A\"]"), ("how much current flows through the 6 ohm resistor in 12 V across 4 ohm + (6 ohm || 3 ohm)", "Quantity[2000/3, \"mA\"]"), ("PartCurrent[Circuit[\"V1 1 0 9V; R1 1 2 350ohm; D1 2 0 led 2V\"], \"D1\"]", "Quantity[20, \"mA\"]"), ("PartCurrent[Circuit[\"V1 1 0 9V; R1 1 0 1k\"], \"R7\"]", "refused no such part")]),
    Entry::run("PartVoltage[circuit: Circuit, part: CircuitPart] -> Any", "the voltage across one part of a circuit", Exact, work::part_voltage).cite(SPICE).cards(&[("Diagram", "CircuitDiagram[circuit]"), ("All parts", "CircuitReport[circuit]")])
        .ask(get!("voltage across {part}", "(voltage|voltage drop|potential difference|volts|voltage drop over) (across|over|on|at|of) [(the|resistor)] {part}"))
        .examples(&[("voltage across R1 in V1 1 0 28V; V2 3 0 7V; R1 1 2 4ohm; R2 2 0 2ohm; R3 2 3 1ohm", "Quantity[20, \"V\"]"), ("PartVoltage[Circuit[\"V1 1 0 12V; R1 1 2 1k; Z1 0 2 5.1V\"], \"Z1\"]", "Quantity[-51/10, \"V\"]")]),
    Entry::run("PartPower[circuit: Circuit, part: CircuitPart] -> Any", "the power that one part of a circuit takes; a source gives, and has a number below 0", Exact, work::part_power).cite("Voltage times current; what all parts take adds up to 0").cards(&[("Diagram", "CircuitDiagram[circuit]"), ("All parts", "CircuitReport[circuit]")])
        .ask(get!("power in {part}", "(power|watts|heat|power dissipated|power dissipation|power loss|power consumed) (in|of|by|at) [(the|resistor)] {part}", concat!("how much power (does|is) [the] {part} (use|take|need|consume|dissipate|dissipated|get) & ", c!())))
        .examples(&[("power in R2 of V1 1 0 28V; V2 3 0 7V; R1 1 2 4ohm; R2 2 0 2ohm; R3 2 3 1ohm", "Quantity[32, \"W\"]")]),
    Entry::run("SourceCurrent[circuit: Circuit] -> List", "what the only source of a circuit gives: current, power and the resistance that it sees", Exact, work::total).cite(SYMPY).cards(&[("Diagram", "CircuitDiagram[circuit]"), ("All parts", "CircuitReport[circuit]")])
        .ask(get!("total current", "(total current|source current|current from the battery|battery current|supply current|total current and power|total power|total resistance|equivalent resistance|current drawn from the battery|current drawn from the source)", concat!("(what current|how much current) (does the battery give|does the source give|does the battery deliver|does the supply deliver|is drawn from the battery|flows in total|flows) & ", c!())))
        .examples(&[("total current of 12 V across 4 ohm + (6 ohm || 3 ohm)", "{\"current out of the source\" -> Quantity[2, \"A\"], \"power of the source\" -> Quantity[24, \"W\"], \"resistance that it sees\" -> Quantity[6, \"ohm\"]}"), ("SourceCurrent[Circuit[\"V1 1 0 9V; V2 2 0 5V; R1 1 2 1k\"]]", "refused several sources")]),
    Entry::run("PowerBalance[circuit: Circuit] -> List", "the power that the sources of a circuit give and that its parts take: both are the same", Exact, work::balance).cite("Tellegen's theorem").laws(&["PowerBalance[circuit][[1, 2]] == PowerBalance[circuit][[2, 2]]"]).ask(get!("power balance", "(power balance|energy balance)"))
        .examples(&[("PowerBalance[Circuit[\"V1 1 0 28V; V2 3 0 7V; R1 1 2 4ohm; R2 2 0 2ohm; R3 2 3 1ohm\"]]", "{\"given\" -> Quantity[140, \"W\"], \"taken\" -> Quantity[140, \"W\"]}")]),
    // ---------- what stands for a circuit ----------
    Entry::run("ResistanceBetween[circuit: Circuit, first: CircuitNode, second: CircuitNode] -> Quantity", "the resistance between two nodes, with all sources taken out", Exact, work::resistance).cite(SPICE).cards(&[("Diagram", "CircuitDiagram[circuit]")])
        .ask(get!("resistance between {first} and {second}", "(resistance|equivalent resistance|total resistance) (between|from) [(node|nodes)] {first} (and|to) [node] {second}")).laws(&["ResistanceBetween[circuit, first, second] == ResistanceBetween[circuit, second, first]"])
        // Twelve resistors as the edges of a cube, from corner to corner
        .examples(&[("ResistanceBetween[Circuit[\"R1 a b 6ohm; R2 a c 6ohm; R3 a d 6ohm; R4 b e 6ohm; R5 b f 6ohm; R6 c e 6ohm; R7 c g 6ohm; R8 d f 6ohm; R9 d g 6ohm; R10 e h 6ohm; R11 f h 6ohm; R12 g h 6ohm\"], \"a\", \"h\"]", "Quantity[5, \"ohm\"]"), ("resistance between a and b in R1 a b 10ohm; R2 b c 20ohm; R3 c a 30ohm", "Quantity[25/3, \"ohm\"]")]),
    Entry::run("TheveninEquivalent[circuit: Circuit, first: CircuitNode = \"out\", second: CircuitNode = \"0\"] -> List", "one voltage source and one resistor that do the same between two nodes as the whole circuit", Exact, work::thevenin).cite(SPICE).cards(&[("Diagram", "CircuitDiagram[circuit]")])
        .ask(get!("thevenin equivalent at {first} and {second}", "(thevenin equivalent|thevenin|thévenin equivalent|thevenin equivalent circuit|thevenin voltage|thevenin resistance|thevenin voltage and resistance) (at|between|from|seen from|seen at) [(node|nodes|terminals)] {first} [(and|to)] [node] [{second}]", "(thevenin equivalent|thevenin|thévenin equivalent) of [the] [circuit] {circuit}"))
        .examples(&[("thevenin equivalent of V1 in 0 12V; R1 in out 10k; R2 out 0 10k", "{\"voltage\" -> Quantity[6, \"V\"], \"resistance\" -> Quantity[5, \"kohm\"], \"current at a short circuit\" -> Quantity[1200, \"uA\"]}"), ("thevenin equivalent at 2 of V1 1 0 28V; V2 3 0 7V; R1 1 2 4ohm; R3 2 3 1ohm", "{\"voltage\" -> Quantity[56/5, \"V\"], \"resistance\" -> Quantity[800, \"mohm\"], \"current at a short circuit\" -> Quantity[14, \"A\"]}")]),
    Entry::run("TheveninOfLoad[circuit: Circuit, part: CircuitPart] -> List", "the source and the resistor that a part of a circuit sees when it is taken out as the load", Exact, work::thevenin_load).cite(SPICE).cards(&[("Diagram", "CircuitDiagram[circuit]")])
        .ask(get!("thevenin equivalent seen by {part}", "(thevenin equivalent|thevenin|thevenin equivalent circuit|thevenin voltage|thevenin resistance) (seen by|for the load|with load|with the load|with respect to|as seen by) [the] [load] {part}"))
        .examples(&[("thevenin equivalent seen by R2 in V1 1 0 28V; V2 3 0 7V; R1 1 2 4ohm; R2 2 0 2ohm; R3 2 3 1ohm", "{\"voltage\" -> Quantity[56/5, \"V\"], \"resistance\" -> Quantity[800, \"mohm\"], \"current at a short circuit\" -> Quantity[14, \"A\"]}")]),
    Entry::run("NortonEquivalent[circuit: Circuit, first: CircuitNode, second: CircuitNode = \"0\"] -> List", "one current source and one resistor that do the same between two nodes as the whole circuit", Exact, work::norton).cite(SPICE).cards(&[("Diagram", "CircuitDiagram[circuit]")])
        .ask(get!("norton equivalent at {first} and {second}", "(norton equivalent|norton|norton equivalent circuit|norton current|norton resistance) (at|between|from|seen from) [(node|nodes|terminals)] {first} [(and|to)] [node] [{second}]"))
        .examples(&[("norton equivalent at 2 of V1 1 0 28V; V2 3 0 7V; R1 1 2 4ohm; R3 2 3 1ohm", "{\"current\" -> Quantity[14, \"A\"], \"resistance\" -> Quantity[800, \"mohm\"]}")]),
    Entry::run("BestLoad[circuit: Circuit, first: CircuitNode, second: CircuitNode = \"0\"] -> List", "the load that gets the most power between two nodes, and how much that is", Exact, work::best_load).cite("The theorem of the greatest power: U^2/(4 R); compared with SymPy 1.14")
        .ask(get!("best load at {first} and {second}", "(maximum power transfer|maximum power|load that gives maximum power|what load gives maximum power|what load gives maximum power transfer|which load gets the most power|load that gets the most power|load for maximum power|load resistance for maximum power|best load|max power transfer) (at|between|from) [(node|nodes|terminals)] {first} [(and|to)] [node] [{second}]"))
        .examples(&[("BestLoad[Circuit[\"V1 1 0 28V; V2 3 0 7V; R1 1 2 4ohm; R3 2 3 1ohm\"], \"2\"]", "{\"best load\" -> Quantity[800, \"mohm\"], \"power in it\" -> Quantity[196/5, \"W\"]}")]),
    Entry::run("Superposition[circuit: Circuit, part: CircuitPart] -> Grid", "what each source alone does to a part, and that it adds up", Exact, work::superposition).cite(SPICE)
        .ask(get!("superposition for {part}", "(superposition|superposition theorem|superposition principle|contribution of each source|effect of each source) (for|of|to|on|at) [(the|resistor)] {part}"))
        .examples(&[("superposition for R2 in V1 1 0 28V; V2 3 0 7V; R1 1 2 4ohm; R2 2 0 2ohm; R3 2 3 1ohm", "Grid[{{\"source\", \"voltage\", \"current\"}, {\"V1 alone\", Quantity[4, \"V\"], Quantity[2, \"A\"]}, {\"V2 alone\", Quantity[4, \"V\"], Quantity[2, \"A\"]}, {\"together\", Quantity[8, \"V\"], Quantity[4, \"A\"]}}]")]),
    // ---------- equations ----------
    Entry::run("NodeEquations[circuit: Circuit] -> List", "the equations of Kirchhoff for the nodes, ready to be solved", Exact, work::node_equations).cite("Kirchhoff's law of currents").cards(&[("Solved", "NodeVoltages[circuit]")])
        .ask(get!("node equations", "(node equations|nodal analysis|nodal equations|node voltage equations|kirchhoff equations|kcl equations|kirchhoff's equations|kcl|node voltage method)"))
        .examples(&[("node equations of V1 1 0 28V; V2 3 0 7V; R1 1 2 4ohm; R2 2 0 2ohm; R3 2 3 1ohm", "{\"2\" -> \"(V(2) - 28 V)/4 Ω + V(2)/2 Ω + (V(2) - 7 V)/1 Ω = 0\"}")]),
    Entry::run("LoopEquations[circuit: Circuit] -> List", "the equations of Kirchhoff for the loops with the current of each", Exact, work::loop_equations).cite("Kirchhoff's law of voltages; the currents are solved from these equations and not from those of the nodes")
        .ask(get!("loop equations", "(loop equations|mesh equations|mesh analysis|mesh currents|mesh current analysis|loop currents|kvl equations|kvl|mesh current method|loop analysis)"))
        .examples(&[("mesh analysis of V1 1 0 28V; V2 3 0 7V; R1 1 2 4ohm; R2 2 0 2ohm; R3 2 3 1ohm", "LoopEquations[Circuit[\"V1 1 0 28V; V2 3 0 7V; R1 1 2 4ohm; R2 2 0 2ohm; R3 2 3 1ohm\"]]"), ("LoopEquations[Circuit[\"V1 1 0 12V; R1 1 2 4ohm; R2 2 0 2ohm\"]]", "{\"loop 1\" -> \"2 Ω I1 - 12 V + 4 Ω I1 = 0\", \"I1\" -> Quantity[2, \"A\"]}")]),
    // ---------- frequencies and time ----------
    Entry::run("CircuitTransferFunction[circuit: Circuit, output: CircuitNode = \"out\"] -> Formula", "the voltage at a node divided by that of the first source, as a formula in s", Exact, work::transfer_formula).cite(SYMPY).cards(&[("Diagram", "CircuitDiagram[circuit]")])
        .ask(get!("transfer function", "(transfer function|vout/vin|vout / vin|transfer function vout/vin|gain formula|voltage transfer function|output over input)", concat!("(transfer function|vout/vin|voltage gain|gain) (at|to) [the] [node] {output} & ", c!()), "[(what is|find|calculate)] [the] (gain|voltage gain|amplification|closed loop gain) (of|for|in) [(a|an|the|this)] [circuit] {circuit}"))
        .examples(&[("gain of a non-inverting amplifier", "(R1 + R2)/R1"), ("transfer function of an rc low pass", "1/(C R s + 1)"), ("Vout/Vin of an RC high pass", "C R s/(C R s + 1)"), ("CircuitTransferFunction[NamedCircuit[\"rlc low pass\"]]", "1/(C L s^2 + C R s + 1)"), ("CircuitTransferFunction[NamedCircuit[\"integrator\"]]", "-1/(C R s)"), ("CircuitTransferFunction[Circuit[\"V1 in 0 1V; R1 in out 1k; C1 out 0 1uF\"]]", "1000/(s + 1000)")]),
    Entry::run("CircuitSystem[circuit: Circuit, output: CircuitNode = \"out\"] -> LinearSystem", "a circuit with numbers as a system for the functions of control: BodePlot, SystemPoles, StepResponse", Exact, work::system).cite(SYMPY)
        .examples(&[("CircuitSystem[Circuit[\"V1 in 0 1V; R1 in out 1k; C1 out 0 1uF\"]]", "LinearSystem[{\"transfer\", {{1000}}, {{1, 1000}}}, {\"variable\" -> \"s\"}]"), ("SystemPoles[CircuitSystem[Circuit[\"V1 in 0 1V; R1 in out 1k; C1 out 0 1uF\"]]]", "{-1000}")]),
    Entry::means("CircuitBodePlot[circuit: Circuit, output: CircuitNode = \"out\"] -> Drawing", "gain and phase of a circuit for every frequency", "BodePlot[CircuitSystem[circuit, output]]").cite("The transfer function on the axis of the frequencies")
        .ask(&["bode plot of {circuit}", "(show|plot|draw|) [(the|a)] (bode plot|frequency response|bode diagram) (of|for) [(the|a)] [circuit] {circuit}"]).examples(&[("bode plot of V1 in 0 1V; R1 in out 1k; C1 out 0 1uF", "CircuitBodePlot[Circuit[\"V1 in 0 1V; R1 in out 1k; C1 out 0 1uF\"]]"), ("Head[CircuitBodePlot[Circuit[\"V1 in 0 1V; R1 in out 1k; C1 out 0 1uF\"]]]", "Drawing")]),
    Entry::run("CircuitAtFrequency[circuit: Circuit, frequency: Frequency] -> Grid", "size and phase of all voltages and currents when every source is a sine wave", Machine, work::at_frequency).cite("The complex resistances of the parts; compared with NumPy")
        .ask(&["voltages at {frequency} in {circuit}", "(solve|analyze|analyse|calculate|simulate|voltages of|currents of|voltages in|currents in|) [the] [circuit] {circuit} at {frequency}", concat!("(voltages|currents|voltages and currents|ac analysis|output) at {frequency} & ", c!())])
        .examples(&[("CircuitAtFrequency[Circuit[\"V1 in 0 10V; R1 in out 1k; C1 out 0 1uF\"], Quantity[1000, \"Hz\"]][[1, 3, {2, 3}]]", "{Quantity[1.57177, \"V\"], Quantity[-80.957, \"deg\"]}"), ("CircuitAtFrequency[Circuit[\"V1 in 0 10V; R1 in out 1k; D1 out 0\"], Quantity[1000, \"Hz\"]]", "refused bend a sine wave")]),
    Entry::run("SwitchedOnSystem[circuit: Circuit, node: CircuitNode = \"out\"] -> LinearSystem", "what a node does after all sources are switched on, as a system whose answer to a step is its voltage", Exact, work::switched).cite("The transform of Laplace of a step is 1/s")
        .examples(&[("SwitchedOnSystem[Circuit[\"V1 in 0 5V; R1 in out 1k; C1 out 0 1uF\"]]", "LinearSystem[{\"transfer\", {{5000}}, {{1, 1000}}}, {\"variable\" -> \"s\"}]")]),
    Entry::means("SwitchedOn[circuit: Circuit, node: CircuitNode = \"out\"] -> Formula", "the voltage at a node after switching on, as a formula in t", "StepFormula[SwitchedOnSystem[circuit, node]]").cite(SYMPY).cards(&[("Picture", "StepPlot[SwitchedOnSystem[circuit, node]]"), ("Diagram", "CircuitDiagram[circuit]")])
        .ask(&["voltage at {node} after switching on in {circuit}", concat!("(voltage|output|what happens) (at|of) {node} after switching on & ", c!()), concat!("(switching on|switch on|transient|transient response|turn on|charging curve|after switching on|step response) & ", c!())])
        .examples(&[("SwitchedOn[Circuit[\"V1 in 0 5V; R1 in out 1k; C1 out 0 1uF\"]]", "5 - 5 E^(-1000 t)")]),
    Entry::run("CircuitImpedance[circuit: Circuit, first: CircuitNode, second: CircuitNode = \"0\"] -> Formula", "the complex resistance between two nodes as a formula in s, with all sources taken out", Exact, work::impedance).cite(SYMPY)
        .ask(get!("impedance between {first} and {second}", "(impedance|input impedance|output impedance) (between|at|from|seen at) [(node|nodes)] {first} [(and|to)] [node] [{second}]"))
        .examples(&[("impedance between a and b of R1 a b R; C1 a b C", "R/(C R s + 1)")]),
    // ---------- small helpers ----------
    Entry::run("DeltaToStar[ab: Resistance, bc: Resistance, ca: Resistance] -> List", "three resistors in a star that do the same as three in a triangle", Exact, work::star).cite(SPICE)
        .ask(&["delta to wye {ab}, {bc}, {ca}", "convert (delta|triangle) {ab} [(and|,)] {bc} [(and|,)] {ca} to (star|wye|y)", "(delta to wye|delta wye|delta to star|delta star|triangle to star|pi to t|delta to y|delta-wye|delta-star) [(conversion|transformation|of|for|with)] {ab} [(and|,)] {bc} [(and|,)] {ca}"])
        .laws(&["StarToDelta[DeltaToStar[ab, bc, ca][[1, 2]], DeltaToStar[ab, bc, ca][[2, 2]], DeltaToStar[ab, bc, ca][[3, 2]]][[1, 2]] == ab"])
        .examples(&[("delta to wye 12 ohm, 6 ohm and 18 ohm", "{\"a\" -> Quantity[6, \"ohm\"], \"b\" -> Quantity[2, \"ohm\"], \"c\" -> Quantity[3, \"ohm\"]}")]),
    Entry::run("StarToDelta[a: Resistance, b: Resistance, c: Resistance] -> List", "three resistors in a triangle that do the same as three in a star", Exact, work::triangle).cite(SPICE)
        .ask(&["wye to delta {a}, {b}, {c}", "convert (wye|y|star) {a} [(and|,)] {b} [(and|,)] {c} to (delta|triangle)", "(wye to delta|wye delta|star to delta|star delta|star to triangle|t to pi|y to delta|wye-delta|star-delta) [(conversion|transformation|of|for|with)] {a} [(and|,)] {b} [(and|,)] {c}"])
        .examples(&[("star to delta 6 ohm, 2 ohm and 3 ohm", "{\"ab\" -> Quantity[12, \"ohm\"], \"bc\" -> Quantity[6, \"ohm\"], \"ca\" -> Quantity[18, \"ohm\"]}")]),
    Entry::run("TransistorResistor[u: Voltage, i: Current, gain: Number = 100] -> List", "the resistor at the base of a transistor that switches a load", Exact, work::base_resistor).cite(SEMI)
        .ask(&["base resistor for {u} to switch {i} with gain {gain}", "[(npn|pnp)] (base resistor|transistor base resistor|resistor at the base|resistor for the base of a transistor) [(for|with|of|from)] {u} & [(to switch|and|for|with|load|load of)] {i} [load] & [(and|with)] [a] [(gain|gain of|beta|hfe|current gain|current gain of)] [{gain}]"])
        .examples(&[("base resistor for 5 V to switch 200 mA with gain 100", "{\"least base current\" -> Quantity[2, \"mA\"], \"largest resistor\" -> Quantity[43/20, \"kohm\"], \"with three times that current\" -> Quantity[2150/3, \"ohm\"]}"), ("TransistorResistor[Quantity[1/2, \"V\"], Quantity[1, \"A\"]]", "refused about 0.7 V")]),
    // ---------- still to come ----------
    Entry::planned("CircuitWaveform[circuit: Circuit, node: CircuitNode, time: Time] -> Any", "the voltage at a node in the course of time for sources of any shape and for diodes; SwitchedOn answers for switching on, CircuitAtFrequency for sine waves").ask(&["(waveform|transient simulation) (at|of) {node} for {time} in {circuit}"]),
    Entry::planned("SmallSignalGain[circuit: Circuit, output: CircuitNode = \"out\"] -> Any", "how a transistor circuit makes small changes larger around its point of rest").ask(&["small signal gain of {circuit}"]),
    Entry::planned("CircuitNoise[circuit: Circuit, output: CircuitNode = \"out\"] -> Any", "the noise that the resistors of a circuit make").ask(&["noise of [the] [circuit] {circuit}"]),
    Entry::planned("LogicCircuit[text: Text] -> Any", "gates and what they make of 0 and 1; TruthTable answers for formulas of logic"),
]);
