//! Laws of motion: from the energies of a thing to its equations, after Lagrange and Hamilton; what is kept, where it rests, how
//! it swings; the force in a rod; runs that move, with the signs of all angles drawn.
//!
//! Typical questions: equations of a double pendulum | lagrangian of a bead on a turning hoop | modes of two coupled masses |
//! hamiltonian of a mass on a spring | conserved quantities of a spherical pendulum | simulate a double pendulum |
//! L = m x'^2/2 - k x^2/2 | tension in the rod of a pendulum | atwood machine 3 kg and 2 kg | degrees of freedom of a double pendulum
//! Truth: SymPy from the places of the masses; every system once more after Newton, without L; the energy along a run; the articles
//! named with the entries; small-angle limits
//! Traps: a friction takes energy, so no energy is promised; a hoop that a motor turns keeps a function that is not the energy;
//! angles of a joined rod from the upright and not from the rod before; chaos ends what numbers can say
//! Later: robots with many joints, wheels that steer, fields, collisions
#![forbid(unsafe_code)]
use quod_area::{Area, Basis::{Exact, Machine}, Entry};
mod case;
mod daily;
mod read;
mod run;
mod words;
mod work;

const SYMPY: &str = "worked again with SymPy from the places of the masses; every system of the list also after Newton, by NewtonEquations";
const MP: &str = "run again with mpmath's solver for differential equations";
const HOOP: &str = "worked again with SymPy; the double pendulum, the swinging Atwood machine, the spherical and the elastic pendulum and the inverted pendulum on a cart compared with their Wikipedia articles, read on 27 December 2026";
macro_rules! of { () => { " [(of|for|to|from|describing|governing|that describe)] [(the motion of|motion of|the system of)] " } }

pub const AREA: Area = Area::new("motionlaws", "Laws of motion", &[
    // ---------- what people type ----------
    Entry::kind("MovingSystem", "something that moves, by name: a pendulum, a double pendulum, a bead on a turning hoop, two coupled masses; or its energies: L = m x'^2/2 - k x^2/2", work::is_case).read(read::case).said(read::said)
        .samples(&[("a double pendulum", "\"double pendulum\""), ("bead on a rotating hoop", "\"bead on a turning hoop\""), ("L = m x'^2/2 - k x^2/2", "{m*Derivative[1][x]^2/2 - k*x^2/2, {x}, t}")]).cards(&[]),
    Entry::kind("NamedSystem", "a system of the list by name, which can be drawn and followed", run::is_named).read(run::name).said(read::said).samples(&[("a double pendulum", "\"double pendulum\"")]),
    Entry::kind("TypedEnergies", "energies that are typed alone: L = ... or T = ... and V = ...", read::is_alone).read(read::alone).only("l&=&'|l&=&’|l&=&′|l&=&ẋ|t&=&'|t&=&’|t&=&ẋ|k&=&'").samples(&[("L = m x'^2/2 - k x^2/2", "EquationsOfMotion[{m*Derivative[1][x]^2/2 - k*x^2/2, {x}, t}]"), ("T = 1/2 m x'^2, V = m g x", "EquationsOfMotion[{m*Derivative[1][x]^2/2 - m*g*x, {x}, t}]")]).cards(&[]),
    Entry::kind("MovingAlone", "the name of such a system typed alone, where it means nothing else", read::is_alone).read(read::alone_name).names(read::names).samples(&[("double pendulum", "EquationsOfMotion[\"double pendulum\"]"), ("kepler problem", "EquationsOfMotion[\"planet\"]")]).cards(&[]),
    Entry::kind("MotionSettings", "numbers for a system: m1 = 2, theta1 = 120 degrees", run::is_settings).read(run::read).said(run::said).samples(&[("m = 2, theta = 60 degrees", "{\"m\" -> 2, \"theta\" -> Quantity[60, \"deg\"]}")]),
    Entry::kind("MassRow", "masses one after the other: 1 kg, 2 kg", daily::is_masses).read(daily::masses).said(daily::said).samples(&[("1 kg and 2 kg", "{Quantity[1, \"kg\"], Quantity[2, \"kg\"]}")]),
    Entry::kind("SpringRow", "stiffnesses one after the other: 100, 50 and 100 N/m", daily::is_springs).read(daily::springs).said(daily::said).samples(&[("100, 50 and 100 N/m", "{Quantity[100, \"N/m\"], Quantity[50, \"N/m\"], Quantity[100, \"N/m\"]}")]),
    Entry::kind("ThreeMoments", "the three main moments of inertia of a body", daily::is_three).read(daily::three).samples(&[("1, 2, 3", "{1, 2, 3}")]),
    Entry::kind("MomentumPairs", "each place with its momentum: {{x, p}}, {{x, px}, {y, py}}", |e| e.args_of("List").is_some_and(|a| !a.is_empty() && a.iter().all(|p| p.args_of("List").is_some_and(|p| p.len() == 2 && p.iter().all(|x| x.as_sym().is_some()))))).read(read::pairs).samples(&[("x and p", "{{x, p}}")]),
    Entry::kind("MechanicsWordName", "a word of this subject: Lagrangian, normal mode, phase space", words::is_term).read(words::term).said(|e| e.as_str().unwrap_or("").into()).samples(&[("the lagrangian", "\"lagrangian\"")]),
    Entry::kind("MechanicsWord", "such a word alone, which is then explained", words::is_told).read(words::alone).names(words::names).samples(&[("lagrangian mechanics", "MechanicsTerm[\"lagrangian mechanics\"]")]).cards(&[("An example", "EquationsOfMotion[\"pendulum\"]")]),
    // ---------- energies and equations ----------
    Entry::run("EquationsOfMotion[system: MovingSystem] -> List", "the equations of motion after Lagrange, one for each coordinate", Exact, work::equations).cite(HOOP)
        .cards(&[("Signs and names", "MotionPicture[system]"), ("See it move", "MotionRun[system]"), ("Energies", "MotionEnergies[system]"), ("What is kept", "KeptQuantities[system]"), ("Places of rest", "RestPoints[system]"), ("Solved for the accelerations", "MotionAccelerations[system]")])
        .ask(&[
            "equations of motion of {system}", concat!("(equations of motion|equation of motion|equations|equation|differential equation|differential equations|euler-lagrange equations|euler lagrange equations|euler-lagrange equation|euler lagrange equation|lagrange equations|lagrange's equations|laws of motion|law of motion|eom|dynamics|dynamic equations)", of!(), "{system} [(using|with|by|from|via)] [the] [(lagrangian|lagrangian mechanics|lagrange|lagrange's equations|euler-lagrange|energies|lagrange method)]"),
            "(derive|find|give me|show|get|work out|write down) the (equations of motion|equation of motion|differential equation|differential equations|euler-lagrange equations|euler lagrange equations) (of|for) {system} [(using|with|by|from|via)] [the] [(lagrangian|lagrangian mechanics|lagrange|lagrange's equations|euler-lagrange|energies|lagrange method)]",
            "(how does|how do) {system} move", "{system} (equations of motion|equation of motion|equations|differential equation|euler-lagrange equations|dynamics|eom)", "(equations of motion|equation of motion) (if|when|where) {system}",
        ])
        .examples(&[
            ("equations of a double pendulum", "EquationsOfMotion[\"double pendulum\"]"), ("equation of motion of a pendulum", "{g Sin[theta[t]] + l theta''[t] == 0}"), ("equation of motion for L = m x'^2/2 - k x^2/2", "{k x[t] + m x''[t] == 0}"), ("derive the equations of motion of a pendulum on a cart", "EquationsOfMotion[\"pendulum on a cart\"]"),
            ("EquationsOfMotion[\"damped mass on a spring\"]", "{b x'[t] + k x[t] + m x''[t] == 0}"), ("EquationsOfMotion[{x^2, {x}, t}]", "refused no speed"), ("EquationsOfMotion[\"dog\"]", "refused"),
        ]),
    Entry::run("LagrangianOf[system: MovingSystem] -> Any", "the energy of motion less the stored energy, in the coordinates of the system", Exact, work::lagrangian).cite(HOOP)
        .cards(&[("Equations of motion", "EquationsOfMotion[system]"), ("Signs and names", "MotionPicture[system]"), ("Energies", "MotionEnergies[system]")])
        .ask(&["lagrangian of {system}", concat!("(lagrangian|lagrange function|lagrangian function)", of!(), "{system}"), "(derive|find|give me|show|write down|what is|what's) the (lagrangian|lagrange function) (of|for) {system}", "{system} lagrangian"])
        .examples(&[("lagrangian of a bead on a turning hoop", "LagrangianOf[\"bead on a turning hoop\"]"), ("lagrangian of a pendulum", "g l m Cos[theta[t]] + l^2 m theta'[t]^2/2"), ("LagrangianOf[\"mass on a spring\"]", "m x'[t]^2/2 - k x[t]^2/2")]),
    Entry::run("MotionEnergies[system: MovingSystem] -> List", "the energy of motion and the stored energy", Exact, work::energy_list).cite(SYMPY).cards(&[("Equations of motion", "EquationsOfMotion[system]"), ("Signs and names", "MotionPicture[system]")])
        .ask(&["energies of {system}", concat!("(kinetic and potential energy|kinetic energy and potential energy|energies|potential and kinetic energy)", of!(), "{system}")])
        .examples(&[("kinetic and potential energy of a pendulum", "{\"energy of motion T\" -> l^2 m theta'[t]^2/2, \"stored energy V\" -> -g l m Cos[theta[t]], \"L = T - V\" -> g l m Cos[theta[t]] + l^2 m theta'[t]^2/2}"), ("MotionEnergies[{x'^2, {x}, t}]", "refused Only L was given")]),
    Entry::run("MotionAccelerations[system: MovingSystem] -> List", "the equations of motion solved for the accelerations", Exact, work::accelerations).cite(HOOP)
        .ask(&["(accelerations|angular acceleration|angular accelerations|acceleration formula) (of|for) {system}", "equations of motion of {system} solved for the (accelerations|angular accelerations)"])
        .examples(&[("accelerations of a pendulum", "{theta''[t] == -g Sin[theta[t]]/l}"), ("MotionAccelerations[\"triple pendulum\"]", "refused fill pages"), ("MotionAccelerations[\"atwood machine\"]", "{x''[t] == g - 2 g m2/(m1 + m2)}")]),
    Entry::run("NewtonEquations[system: MovingSystem] -> List", "the same equations after Newton: forces and accelerations along each way that is open, without L", Exact, work::newton).cite(SYMPY)
        .ask(&["(newton's equations|newtons equations|newton equations|equations after newton|newtonian equations|newton's second law) (of|for) {system}", "equations of motion of {system} (using|with|by|from|after) (newton|newton's laws|newtons laws|newton's second law|forces)", "check the equations of [motion of] {system}"])
        .examples(&[("newton's equations for a pendulum", "{l m (l theta''[t] + g Sin[theta[t]]) == 0}"), ("Length[NewtonEquations[\"double pendulum\"]]", "2"), ("NewtonEquations[\"spinning top\"]", "refused a body that turns"), ("NewtonEquations[{x'^2, {x}, t}]", "refused from the list")]),
    // ---------- Hamilton ----------
    Entry::run("HamiltonianOf[system: MovingSystem] -> Any", "Hamilton's function in places and momenta", Exact, work::hamiltonian).cite(SYMPY).cards(&[("Hamilton's equations", "HamiltonEquations[system]"), ("Momenta", "MotionMomenta[system]")])
        .ask(&["hamiltonian of {system}", concat!("(hamiltonian|hamilton function|hamiltonian function|classical hamiltonian)", of!(), "{system}"), "(derive|find|give me|show|write down|what is|what's) the (hamiltonian|hamilton function) (of|for) {system}", "{system} hamiltonian"])
        .examples(&[("hamiltonian of a mass on a spring", "k x^2/2 + px^2/(2 m)"), ("hamiltonian of a pendulum", "ptheta^2/(2 l^2 m) - g l m Cos[theta]"), ("HamiltonianOf[\"damped pendulum\"]", "refused Friction"), ("HamiltonianOf[{x'^4, {x}, t}]", "refused squares of the speeds")]),
    Entry::run("HamiltonEquations[system: MovingSystem] -> List", "the rates of all places and momenta after Hamilton", Exact, work::hamilton_equations).cite(SYMPY)
        .ask(&["hamilton's equations of {system}", concat!("(hamilton's equations|hamiltons equations|hamilton equations|canonical equations|hamiltonian equations)", of!(), "{system}")])
        .examples(&[("hamilton's equations of a mass on a spring", "{x'[t] == px[t]/m, px'[t] == -k x[t]}")]),
    Entry::run("MotionMomenta[system: MovingSystem] -> List", "the momentum that belongs to each coordinate", Exact, work::momenta).cite(SYMPY)
        .ask(&["(canonical momenta|canonical momentum|conjugate momenta|conjugate momentum|generalized momenta|generalized momentum|generalised momenta) (of|for) {system}"])
        .examples(&[("canonical momenta of a planet", "{pr -> m r'[t], pphi -> m phi'[t] r[t]^2}")]),
    Entry::run("PoissonBracket[f: Formula, g: Formula, pairs: MomentumPairs = {{x, p}}] -> Any", "Poisson's bracket of two functions of places and momenta", Exact, work::bracket).cite("the definition: the sum of df/dq dg/dp - df/dp dg/dq")
        .ask(&["(poisson bracket|poisson brackets|poisson's bracket) (of|for) {f} and {g} [(,|with|in|for) {pairs}]"])
        .laws(&["PoissonBracket[f, f, {{x, p}}] === 0"]).examples(&[("poisson bracket of x^2 and p^2", "4 p x"), ("PoissonBracket[x, p, {{x, p}}]", "1"), ("PoissonBracket[x^2, p^2, {{x, p}}]", "4 p x"), ("PoissonBracket[x py - y px, x, {{x, px}, {y, py}}]", "y"), ("PoissonBracket[x, p, {x, p}]", "refused pairs")]),
    // ---------- what is kept, where it rests, how it swings ----------
    Entry::run("KeptQuantities[system: MovingSystem] -> List", "what stays the same while it moves: energy and momenta", Exact, work::kept).cite(SYMPY)
        .ask(&["(conserved quantities|what is conserved|what is kept|constants of motion|constants of the motion|integrals of motion|conservation laws|conserved quantity|which quantities are conserved|what quantities are conserved|what stays the same) (of|for|in|by) {system}", "is (energy|the energy|momentum|angular momentum|the angular momentum|mechanical energy) (conserved|kept|constant|preserved) (in|for|by|of) {system}"])
        .examples(&[("conserved quantities of a planet", "{\"energy\" -> m r'[t]^2/2 + m phi'[t]^2 r[t]^2/2 - m mu/r[t], \"momentum of phi\" -> m phi'[t] r[t]^2}"), ("is energy conserved in a damped pendulum", "\"Nothing that these two rules find: neither the energy nor the momentum of a coordinate is kept\""), ("Length[KeptQuantities[\"spinning top\"]]", "3")]),
    Entry::run("RestPoints[system: MovingSystem] -> List", "where it can stay at rest, and whether it comes back when it is pushed", Exact, work::rest_points).cite(SYMPY)
        .ask(&["(equilibrium|equilibria|equilibrium points|equilibrium positions|equilibrium angle|rest points|places of rest|points of rest|equilibrium position|stable equilibrium|stability|stable positions|fixed points) (of|for|in) {system}", "where (can|does|will) {system} (rest|come to rest|stay|stay at rest|be at rest|balance)", "is {system} (stable|unstable)"])
        .examples(&[("equilibrium points of a pendulum", "{\"theta at 0\" -> \"stable: pushed a little, it swings around this place\", \"theta at Pi\" -> \"not stable: the smallest push and it leaves\"}"), ("Length[RestPoints[\"bead on a turning hoop\"]]", "3"), ("RestPoints[\"driven mass on a spring\"]", "refused no place of rest")]),
    Entry::run("SmallMotions[system: MovingSystem, rest: Integer = 1] -> List", "the frequencies and shapes of small motions around a place of rest", Exact, work::small).cite(SYMPY)
        .cards(&[("Places of rest", "RestPoints[system]"), ("Signs and names", "MotionPicture[system]")])
        .ask(&["(modes|normal modes|small oscillations|small motions|eigenfrequencies|natural frequencies|normal mode frequencies|mode shapes|vibration modes|eigenmodes|oscillation modes|small oscillation frequency|natural frequency|frequency of small oscillations|frequencies of small oscillations|angular frequency|normal frequencies|frequencies) (of|for|in) {system}", "{system} (normal modes|modes|small oscillations|natural frequencies|eigenfrequencies|natural frequency)"])
        .examples(&[("modes of two coupled masses", "{\"mode 1: angular frequency\" -> Sqrt[k]/Sqrt[m], \"mode 1: shape\" -> {1, 1}, \"mode 2: angular frequency\" -> Sqrt[k + 2 kc]/Sqrt[m], \"mode 2: shape\" -> {1, -1}}"), ("small oscillations of a pendulum", "{\"angular frequency\" -> Sqrt[g]/Sqrt[l]}"), ("SmallMotions[\"pendulum\", 2]", "{\"leaves, growing with the rate\" -> Sqrt[g]/Sqrt[l]}"), ("SmallMotions[\"pendulum\", 5]", "refused 2 places")]),
    Entry::run("LinearizedMotion[system: MovingSystem, rest: Integer = 1] -> List", "the motion close to a place of rest as x' = A x + B u, for whoever wants to steer it", Exact, work::linear).cite(SYMPY)
        .ask(&["(linearize|linearise|linearized|linearised|linearization of|linearisation of|state space model of|state space form of|state space of) {system}", "(linearized|linearised) equations [of motion] (of|for) {system}"])
        .examples(&[("linearize an inverted pendulum on a cart", "{\"A\" -> {{0, 0, 1, 0}, {0, 0, 0, 1}, {0, -g m/M, 0, 0}, {0, g (m + M)/(l M), 0, 0}}, \"B\" -> {{0}, {0}, {1/M}, {-1/(l M)}}}"), ("LinearizedMotion[\"damped pendulum\"]", "{\"A\" -> {{0, 1}, {-g/l, -b/m}}, \"B\" -> {{0}, {1/(l^2 m)}}}")]),
    Entry::run("HoldingForce[system: NamedSystem] -> Any", "the pull in a rod or the push of a ball: the force that keeps a length as it is", Exact, work::holding).cite(SYMPY)
        .ask(&["(tension|pull|force|tension force|rod force|string tension|constraint force|lagrange multiplier|force of constraint) (in|on|for|of|along) [the] [(rod|string|first rod|rope|cord|constraint|rod of|string of|first rod of|rope of|cord of)] [(of|in)] {system}", "(normal force|force of the ball|constraint force) (on|of|for) [a] {system}"])
        .examples(&[("tension in the rod of a pendulum", "l m theta'[t]^2 + g m Cos[theta[t]]"), ("HoldingForce[\"planet\"]", "refused worked out for these")]),
    Entry::run("MechanicalFreedom[system: MovingSystem] -> Integer", "how many numbers say where everything is", Exact, work::freedom).cite("a count of the coordinates in the table src/case.rs")
        .ask(&["(degrees of freedom|number of degrees of freedom|how many degrees of freedom|generalized coordinates|generalised coordinates) (of|for|in|does|has) {system} [have]"])
        .examples(&[("degrees of freedom of a double pendulum", "2"), ("how many degrees of freedom does a spherical pendulum have", "2")]),
    // ---------- see it ----------
    Entry::run("MotionPicture[system: NamedSystem] -> Drawing", "the system standing still, with an arrow and a name for every coordinate", Machine, run::picture).cite("the table src/case.rs, from which the equations are made as well")
        .cards(&[("Equations of motion", "EquationsOfMotion[system]"), ("See it move", "MotionRun[system]")])
        .ask(&["(picture|drawing|sketch|diagram|coordinates|signs|signs of the angles) (of|for|in) {system}", "(draw|sketch) {system}"])
        .examples(&[("draw a double pendulum", "MotionPicture[\"double pendulum\"]"), ("Head[MotionPicture[\"planet\"]]", "Drawing")]),
    Entry::run("MotionRun[system: NamedSystem, settings: MotionSettings = {}] -> Any", "the system moving, with a slider for the time and for every mass, length and beginning", Machine, run::run).cite(MP)
        .cards(&[("Equations of motion", "EquationsOfMotion[system]")])
        .ask(&["(animate|animation of|show the motion of|show me the motion of|motion of|run|watch|simulate the motion of) {system} [(with|where|for|,)] {settings}", "(animate|animation of|show the motion of|show me the motion of|motion of|watch|simulate the motion of) {system}", "(simulate|simulation of) {system} (with|where|for|,) {settings}"])
        .examples(&[("animate a bead on a turning hoop", "MotionRun[\"bead on a turning hoop\"]"), ("animate a double pendulum with m2 = 3, theta1 = 90 degrees", "MotionRun[\"double pendulum\", {\"m2\" -> 3, \"theta1\" -> Quantity[90, \"deg\"]}]"), ("MotionRun[\"pendulum\", {\"mass\" -> 2}]", "refused has no mass"), ("MotionRun[\"pendulum\", {\"l\" -> 0}]", "refused larger than 0")]),
    Entry::run("DoublePendulumWorld[length1: Length = Quantity[1, \"m\"], length2: Length = Quantity[1, \"m\"]] -> Any", "two pendulums joined to each other, moving", Machine, run::double).cite(MP)
        .cards(&[("Equations of motion", "EquationsOfMotion[\"double pendulum\"]")])
        .ask(&["simulate a double pendulum", "[(simulate|animate|show me|show|simulation of|simulator for)] [a] double pendulum (simulation|animation|simulator)", "(simulate|show me|simulation of) [a] double pendulum", "chaotic pendulum"])
        .examples(&[("simulate a double pendulum", "DoublePendulumWorld[]"), ("Head[DoublePendulumWorld[]]", "Manipulate")]),
    Entry::run("MotionMoment[system: NamedSystem, settings: MotionNumbers, time: Number] -> Drawing", "one moment of a run: the system, the way of its last mass, and every coordinate over the time", Machine, run::moment).cite(MP)
        .examples(&[("Head[MotionMoment[\"double pendulum\", {}, 2]]", "Drawing"), ("MotionMoment[\"pendulum\", {1, 2}, 2]", "refused has 5 settings")]),
    Entry::kind("MotionNumbers", "settings with their names, or all numbers in the order of MotionLetters", |e| run::is_settings(e) || e.args_of("List").is_some_and(|a| a.iter().all(|x| x.is_number()))).samples(&[("{1, 2}", "{1, 2}")]),
    Entry::run("MotionState[system: NamedSystem, settings: MotionSettings, time: Any] -> List", "where everything is after some seconds, in numbers, with the energy", Machine, run::state).cite(MP)
        .examples(&[("QuantityMagnitude[MotionState[\"pendulum\", {\"theta\" -> 90, \"g\" -> 10}, 1][[2, 2]]]", "-81.4699282565569"), ("MotionState[\"double pendulum\", {}, 300]", "refused no longer agree")]),
    Entry::run("EnergyDrift[system: NamedSystem, settings: MotionSettings = {}] -> Number", "by which part the energy moves over a whole run: a check of the equations and of the numbers at once", Machine, run::drift).cite("the energy is the sum of both energies of the system, which the equations do not know")
        .examples(&[("EnergyDrift[\"double pendulum\"] < 10^-6", "True"), ("EnergyDrift[\"planet\"] < 10^-6", "True"), ("EnergyDrift[\"damped pendulum\"]", "refused does change")]),
    Entry::run("MotionLetters[system: NamedSystem] -> List", "the letters of a system, what they mean and where they stand at first", Machine, run::table).cite("the table src/case.rs")
        .ask(&["(letters|symbols|settings|variables) (of|in) the {system} (equations|system|model|animation)"])
        .examples(&[("Length[MotionLetters[\"pendulum\"]]", "5")]),
    Entry::run("MovingSystems[] -> List", "the names of all systems that are there", Machine, run::systems).cite("the table src/case.rs")
        .ask(&["(which|what) (mechanical systems|systems of mechanics|moving systems) (are there|do you know|can you do)", "list of mechanical systems"]).examples(&[("which mechanical systems are there", "MovingSystems[]"), ("MemberQ[MovingSystems[], \"double pendulum\"]", "True")]),
    // ---------- with numbers ----------
    Entry::run("NormalModes[masses: MassRow, springs: SpringRow] -> List", "the frequencies and shapes of masses in a row with springs between them", Machine, daily::modes).cite("worked again with mpmath: the eigenvalues of the same matrix")
        .cards(&[("As a picture", "ModePicture[masses, springs]")])
        .ask(&["modes of masses {masses} with springs {springs}", "(modes|normal modes|frequencies|natural frequencies|eigenfrequencies|vibration modes|normal mode frequencies) (of|for) [(masses|the masses)] {masses} [(with|and|joined by|connected by|between|,)] [the] (springs|spring|spring constants|spring constant|stiffnesses|k =) [(of|with)] {springs}", "masses {masses} [(,|and|with|;)] springs {springs} [(,|;)] [(normal modes|modes|frequencies|natural frequencies)]"])
        .examples(&[("modes of masses 1, 1 with springs 100, 50, 100", "NormalModes[{Quantity[1, \"kg\"], Quantity[1, \"kg\"]}, {Quantity[100, \"N/m\"], Quantity[50, \"N/m\"], Quantity[100, \"N/m\"]}]"), ("NormalModes[{1, 1}, {100, 50, 100}]", "{\"mode 1: frequency\" -> Quantity[1.59154943091895, \"Hz\"], \"mode 1: shape\" -> {1., 1.}, \"mode 2: frequency\" -> Quantity[2.25079079039277, \"Hz\"], \"mode 2: shape\" -> {1., -1.}}"), ("NormalModes[{1, 1}, {1, 2, 3, 4}]", "refused 2 masses in a row")]),
    Entry::run("ModePicture[masses: MassRow, springs: SpringRow] -> Drawing", "every mode as a row of masses, with arrows for how far each goes", Machine, daily::modes_plot).cite("the figures of NormalModes").examples(&[("Head[ModePicture[{1, 2, 1}, {10, 10, 10, 10}]]", "Drawing")]),
    Entry::run("AtwoodMachine[m1: Mass, m2: Mass] -> List", "two weights on a string over a pulley: how fast they get and how the string is pulled", Exact, daily::atwood).cite("Wikipedia, Atwood machine, read on 27 December 2026")
        .cards(&[("Where this comes from", "EquationsOfMotion[\"atwood machine\"]")])
        .ask(&["atwood machine with {m1} and {m2}", "(atwood machine|atwood's machine|atwoods machine|two masses over a pulley|two weights over a pulley|pulley with two masses|masses on a pulley|masses over a pulley|pulley) [(with|of|,|:|masses|with masses|with masses of)] {m1} (and|,) {m2} [(acceleration|tension)]", "(masses|weights|two masses) [of] {m1} and {m2} [(hang|hanging)] (over|on|from) (a|the|one) [(frictionless|massless|light)] pulley [(acceleration|tension)]", "acceleration of (masses|two masses|weights) {m1} and {m2} (over|on) a pulley"])
        .examples(&[("atwood machine 3 kg and 2 kg", "{\"acceleration\" -> Quantity[196133/100000, \"m/s^2\"], \"tension of the string\" -> Quantity[2941995/125000, \"N\"], \"force on the axis of the pulley\" -> Quantity[2941995/62500, \"N\"]}")]),
    Entry::run("TablePull[block: Mass, weight: Mass, friction: Number = 0] -> List", "a block on a table that a hanging weight pulls over a pulley", Exact, daily::table).cite("Newton's second law for both masses; worked again in Python with fractions")
        .cards(&[("Where this comes from", "EquationsOfMotion[\"block pulled by a hanging mass\"]")])
        .ask(&["{block} (block|mass|cart) on a [(frictionless|smooth|horizontal)] table [is] [(pulled by|connected to|with|and|tied to|attached to)] [a] [(hanging)] {weight} [(hanging|hanging mass|hanging weight|weight|mass)] [over a pulley] [(,|with|and)] [friction {friction}]"])
        .examples(&[("2 kg block on a table pulled by a hanging 1 kg", "{\"acceleration\" -> Quantity[196133/60000, \"m/s^2\"], \"tension of the string\" -> Quantity[196133/30000, \"N\"]}"), ("TablePull[Quantity[5, \"kg\"], Quantity[1, \"kg\"], 1/2]", "{\"acceleration\" -> Quantity[0, \"m/s^2\"], \"tension of the string\" -> Quantity[196133/20000, \"N\"]}"), ("TablePull[Quantity[5, \"kg\"], Quantity[1, \"kg\"], -1]", "refused never negative")]),
    Entry::run("ConicalPendulum[l: Length, angle: Angle] -> List", "a pendulum that goes round in a circle: time, speed and pull", Machine, daily::conical).cite("Wikipedia, Conical pendulum, read on 27 December 2026")
        .ask(&["conical pendulum of {l} at {angle}", "conical pendulum [(of|with|,|:)] [(length|string)] {l} [(,|and|at|with)] [(an angle of|angle|at an angle of)] {angle}"])
        .examples(&[("conical pendulum 1 m at 30 degrees", "{\"time for one round\" -> Quantity[1.86717423703097, \"s\"], \"speed\" -> Quantity[1.68253856082832, \"m/s\"], \"radius of the circle\" -> Quantity[0.5, \"m\"], \"pull in the string, as a multiple of the weight\" -> 1.15470053837925}"), ("ConicalPendulum[Quantity[1, \"m\"], Quantity[90, \"deg\"]]", "refused between 0 and 90")]),
    Entry::run("HoopRest[radius: Length, spin: AngularSpeed] -> List", "where a bead settles on a hoop that turns", Machine, daily::hoop).cite(SYMPY)
        .ask(&["(where does|where will|angle of) [a] [the] bead [(rest|settle|stay)] on a [(turning|rotating|spinning)] hoop [(of radius|with radius|radius)] {radius} [(at|turning at|turning with|with|,|spinning at|rotating at)] {spin}"])
        .examples(&[("where does the bead settle on a hoop of radius 0.5 m turning at 60 rpm", "HoopRest[Quantity[1/2, \"m\"], Quantity[60, \"rpm\"]]"), ("QuantityMagnitude[HoopRest[Quantity[1, \"m\"], Quantity[1, \"rad/s\"]][[1, 2]]]", "0.")]),
    Entry::run("BallLeaves[radius: Length] -> List", "where something that slides down a smooth ball leaves it", Machine, daily::ball).cite("the push of the ball, HoldingForce[\"mass on a ball\"], and the energy; worked again with SymPy")
        .ask(&["(where|at what angle|when) does (a mass|a block|an object|something|a particle|a body|it) [(sliding|slide|that slides)] [(down|off|on|from)] [(a|the)] [(smooth|frictionless)] (sphere|ball|hemisphere|dome) [of] [radius] {radius} (leave|lose contact|leave the surface|leave it|fall off|come off|leave the sphere)"])
        .examples(&[("at what angle does a mass sliding off a sphere of radius 3 m lose contact", "{\"angle from the top\" -> Quantity[48.1896851042214, \"deg\"], \"height lost until then\" -> Quantity[1, \"m\"], \"speed there\" -> Quantity[Sqrt[196133]/100, \"m/s\"]}")]),
    Entry::means("BallLeavesAnywhere[] -> List", "the same for a ball of any size: the angle does not depend on it", "BallLeaves[Quantity[1, \"m\"]]").taken("The angle is the same for every ball. Height and speed are given for a radius of 1 m.")
        .ask(&["(where|at what angle|when) does (a mass|a block|an object|something|a particle|a body|it) [(sliding|slide|that slides)] [(down|off|on|from)] (a|the) [(smooth|frictionless)] (sphere|ball|hemisphere|dome) (leave|lose contact|leave the surface|leave it|fall off|come off|leave the sphere)"]).examples(&[("at what angle does a mass sliding off a sphere leave it", "BallLeaves[Quantity[1, \"m\"]]")]),
    Entry::run("SpinStability[moments: ThreeMoments] -> List", "around which of its axes a free body spins steadily", Machine, daily::spin).cite("Wikipedia, Tennis racket theorem, read on 27 December 2026, from the equations of Euler")
        .ask(&["(spin stability|stability of spin|stable axes|stable spin axes|stable rotation axes|which axes are stable) (of|for) [a body] [(with|with moments|moments|with moments of inertia|moments of inertia|with principal moments)] {moments}"])
        .examples(&[("spin stability of moments 1, 2, 3", "SpinStability[{1, 2, 3}]"), ("StringContainsQ[SpinStability[{1, 2, 5/2}][[2, 2]], \"not stable\"]", "True"), ("SpinStability[{1, 1, 3}]", "refused no such body")]),
    // ---------- words and steps ----------
    Entry::run("MechanicsTerm[term: MechanicsWordName] -> Text", "a word of this subject in plain sentences: Lagrangian, normal mode, Noether's theorem", Exact, words::explain).cite("the definitions of any textbook; what the examples say is worked out by the entries of this area")
        .ask(&["what is a {term}", "(what is|what are|what's|whats|explain|define|meaning of|definition of|how do i use|tell me about) [(a|an|the)] {term} [(in simple words|simply|in plain words|in simple terms)]", "(what does|how does) [(a|an|the)] {term} (mean|work|do|say)", "{term} (explained|definition|meaning|explanation|in simple words|simply explained)"])
        .examples(&[("what is a lagrangian", "MechanicsTerm[\"lagrangian\"]"), ("StringContainsQ[MechanicsTerm[\"noether's theorem\"], \"energy\"]", "True")]),
    Entry::rule("MotionMomentum", "derive L by the speed: the momentum that belongs to this coordinate", "a_", "a").hint("How does L change when only the speed changes?"),
    Entry::rule("MotionRate", "how fast this momentum changes", "a_", "a").hint("Derive the momentum by the time. Places and speeds both change."),
    Entry::rule("MotionPush", "derive L by the coordinate itself: what pushes along it", "a_", "a").hint("How does L change when only the place changes?"),
    Entry::rule("MotionHamilton", "each place changes with the derivative of H by its momentum, each momentum with that by its place, with a minus", "a_", "a").hint("Derive H by p for q', and by q for p' with a minus."),
    // ---------- later ----------
    Entry::planned("ManyJoints[] -> Any", "Robots with many joints are not there yet. Up to three joined rods are: equations of a triple pendulum").ask(&["(robot arm|robot with joints|n-link pendulum|four bar linkage) equations of motion", "equations of motion of a (robot arm|robot|robotic arm|n pendulum|chain|quadruple pendulum)"]),
    Entry::planned("FieldLagrangian[] -> Any", "Fields, such as a string or light with an energy at every place, are not there yet. Things with a few coordinates are: lagrangian of a double pendulum").ask(&["lagrangian of (a field|a scalar field|the electromagnetic field|qed|the standard model|a vibrating string|a string)"]),
]);
