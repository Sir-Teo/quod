//! The table of things that move: where every mass stands for given coordinates, what stores energy beside its height, and how
//! each coordinate is counted. Everything else, the energies, the equations, the pictures, is made from these lines.
use quod_area::fold;
use quod_expr::Expr;

/// What a picture draws beside the masses. Places are "x, y" in the letters of the system.
pub enum Part {
    Rod(&'static str, &'static str),
    Spring(&'static str, &'static str),
    /// Something fixed: a wall, a table, a track.
    Fixed(&'static str, &'static str),
    /// A circle: middle and radius.
    Ring(&'static str, &'static str),
}
/// How the picture shows which way a coordinate counts.
pub enum Sign {
    /// An angle around a point, from one direction to another, both counted as everywhere from the right to the left, in radians.
    Turn(&'static str, &'static str, &'static str),
    /// A way from one place to another.
    Way(&'static str, &'static str),
}
pub struct Letter {
    pub name: &'static str,
    pub value: f64,
    pub unit: &'static str,
    pub label: &'static str,
}
const fn letter(name: &'static str, value: f64, unit: &'static str, label: &'static str) -> Letter {
    Letter { name, value, unit, label }
}
pub struct Case {
    pub name: &'static str,
    /// Other names, with | between them.
    pub also: &'static str,
    pub title: &'static str,
    /// A letter and what it means, with its sign.
    pub coords: &'static [(&'static str, &'static str, Sign)],
    pub letters: &'static [Letter],
    /// A mass and its place: x to the right, y upwards, z towards the reader.
    pub bodies: &'static [(&'static str, [&'static str; 3])],
    /// Does the weight take part?
    pub heavy: bool,
    /// Energy of motion beside that of the masses, such as that of turning.
    pub turning: &'static str,
    /// Energy stored beside that of the height.
    pub stored: &'static str,
    /// What stands in L and is neither: a magnetic field.
    pub other: &'static str,
    /// Half of the power that friction takes: Rayleigh's function.
    pub friction: &'static str,
    /// Places of rest that are tried first, as lists in the order of the coordinates.
    pub rests: &'static [&'static str],
    /// The letter of a length that something holds fast, and what holds it.
    pub held: Option<(&'static str, &'static str)>,
    pub taken: &'static str,
    pub parts: &'static [Part],
    /// Where a run begins, with the speeds behind the places, and how many seconds it lasts.
    pub start: &'static [f64],
    pub seconds: f64,
}
use Part::*;
use Sign::*;
const G: Letter = letter("g", 9.81, "m/s^2", "gravity");
const M: Letter = letter("m", 1.0, "kg", "mass");
const L: Letter = letter("l", 1.0, "m", "length");
const M1: Letter = letter("m1", 1.0, "kg", "first mass");
const M2: Letter = letter("m2", 1.0, "kg", "second mass");
const L1: Letter = letter("l1", 1.0, "m", "first length");
const L2: Letter = letter("l2", 1.0, "m", "second length");
const K: Letter = letter("k", 10.0, "N/m", "stiffness");
const RADIUS: Letter = letter("R", 1.0, "m", "radius");
const RODS: &str = "rods weigh nothing and do not bend, the masses are points, and nothing rubs";
const SPRINGS: &str = "springs weigh nothing and pull in proportion to how far they are stretched, and nothing rubs";
const HANGING: &str = "the angle from hanging straight down, positive to the right";
/// Everything that most systems do not have.
const NONE: Case = Case { name: "", also: "", title: "", coords: &[], letters: &[], bodies: &[], heavy: true, turning: "0", stored: "0", other: "0", friction: "0", rests: &[], held: None, taken: RODS, parts: &[], start: &[], seconds: 10.0 };

pub const CASES: &[Case] = &[
    Case { name: "pendulum", also: "simple pendulum|plane pendulum|mathematical pendulum|single pendulum|swinging pendulum|planar pendulum|ideal pendulum", title: "A pendulum",
        coords: &[("theta", HANGING, Turn("0, 0", "-Pi/2", "theta - Pi/2"))], letters: &[M, L, G], bodies: &[("m", ["l Sin[theta]", "-l Cos[theta]", "0"])],
        rests: &["{0}", "{Pi}"], held: Some(("l", "the rod")), parts: &[Rod("0, 0", "l Sin[theta], -l Cos[theta]")], start: &[0.8, 0.0], ..NONE },
    Case { name: "damped pendulum", also: "pendulum with friction|friction pendulum|pendulum with damping|pendulum with air resistance", title: "A pendulum with friction",
        coords: &[("theta", HANGING, Turn("0, 0", "-Pi/2", "theta - Pi/2"))], letters: &[M, L, G, letter("b", 0.3, "N s/m", "friction")], bodies: &[("m", ["l Sin[theta]", "-l Cos[theta]", "0"])],
        friction: "b l^2 theta'^2/2", rests: &["{0}", "{Pi}"], taken: "the friction pulls back with b times the speed, the rod weighs nothing, and the mass is a point", parts: &[Rod("0, 0", "l Sin[theta], -l Cos[theta]")], start: &[1.2, 0.0], ..NONE },
    Case { name: "physical pendulum", also: "compound pendulum|swinging body|swinging rod|rod pendulum|pendulum with moment of inertia", title: "A body that swings around an axis",
        coords: &[("theta", "the angle of the centre of mass from hanging straight down, positive to the right", Turn("0, 0", "-Pi/2", "theta - Pi/2"))], letters: &[M, letter("d", 0.5, "m", "distance from the axis to the centre of mass"), letter("J", 0.0833333, "kg m^2", "moment of inertia about the centre of mass"), G],
        bodies: &[("m", ["d Sin[theta]", "-d Cos[theta]", "0"])], turning: "J theta'^2/2", rests: &["{0}", "{Pi}"], taken: "the body is stiff and the axis does not rub. J is the moment of inertia about the centre of mass, m L^2/12 for a thin rod of length L", parts: &[Rod("0, 0", "2 d Sin[theta], -2 d Cos[theta]")], start: &[0.8, 0.0], ..NONE },
    Case { name: "mass on a spring", also: "mass on spring|spring mass system|mass spring system|mass-spring system|spring-mass system|spring|harmonic oscillator|simple harmonic oscillator|oscillator|block on a spring|mass and spring|1d harmonic oscillator", title: "A mass on a spring",
        coords: &[("x", "how far the mass is from rest, positive where the spring is stretched", Way("0, -1/3", "x, -1/3"))], letters: &[M, K], bodies: &[("m", ["x", "0", "0"])], heavy: false, stored: "k x^2/2", rests: &["{0}"], taken: SPRINGS,
        parts: &[Spring("-3/2, 0", "x, 0"), Fixed("-3/2, -1/4", "-3/2, 1/4")], start: &[0.5, 0.0], ..NONE },
    Case { name: "damped mass on a spring", also: "damped harmonic oscillator|damped oscillator|damped spring|mass spring damper|mass-spring-damper|mass spring damper system|mass-spring-damper system|spring with friction|spring with damping|spring damper", title: "A mass on a spring with friction",
        coords: &[("x", "how far the mass is from rest, positive where the spring is stretched", Way("0, -1/3", "x, -1/3"))], letters: &[M, K, letter("b", 0.6, "N s/m", "friction")], bodies: &[("m", ["x", "0", "0"])], heavy: false, stored: "k x^2/2", friction: "b x'^2/2", rests: &["{0}"], taken: "the spring weighs nothing and pulls in proportion to its stretch, and the friction pulls back with b times the speed",
        parts: &[Spring("-3/2, 0", "x, 0"), Fixed("-3/2, -1/4", "-3/2, 1/4")], start: &[0.5, 0.0], ..NONE },
    Case { name: "driven mass on a spring", also: "driven oscillator|driven harmonic oscillator|forced oscillator|forced harmonic oscillator|forced oscillation", title: "A mass on a spring that is pushed to and fro",
        coords: &[("x", "how far the mass is from rest, positive where the spring is stretched", Way("0, -1/3", "x, -1/3"))], letters: &[M, K, letter("F", 1.0, "N", "strength of the push"), letter("w", 2.0, "rad/s", "angular speed of the push")], bodies: &[("m", ["x", "0", "0"])], heavy: false, stored: "k x^2/2 - F x Cos[w t]", taken: SPRINGS,
        parts: &[Spring("-3/2, 0", "x, 0"), Fixed("-3/2, -1/4", "-3/2, 1/4")], start: &[0.0, 0.0], seconds: 20.0, ..NONE },
    Case { name: "spring pendulum", also: "elastic pendulum|pendulum with a spring instead of a rod|pendulum on a spring|swinging spring|spring-pendulum|pendulum with a spring", title: "A pendulum whose rod is a spring",
        coords: &[("x", "how far the spring is stretched beyond its own length", Way("l Sin[theta], -l Cos[theta]", "(l + x) Sin[theta], -(l + x) Cos[theta]")), ("theta", HANGING, Turn("0, 0", "-Pi/2", "theta - Pi/2"))], letters: &[M, letter("l", 1.0, "m", "length of the spring without load"), letter("k", 40.0, "N/m", "stiffness"), G],
        bodies: &[("m", ["(l + x) Sin[theta]", "-(l + x) Cos[theta]", "0"])], stored: "k x^2/2", rests: &["{m g/k, 0}"], taken: "the spring weighs nothing, stays straight and pulls in proportion to its stretch, and nothing rubs", parts: &[Spring("0, 0", "(l + x) Sin[theta], -(l + x) Cos[theta]")], start: &[0.4, 0.5, 0.0, 0.0], ..NONE },
    Case { name: "double pendulum", also: "two joined pendulums|two pendulums joined|pendulum on a pendulum|two linked pendulums|compound double pendulum|joined pendulums|two pendulums joined to each other", title: "Two pendulums joined to each other",
        coords: &[("theta1", "the angle of the first rod from hanging straight down, positive to the right", Turn("0, 0", "-Pi/2", "theta1 - Pi/2")), ("theta2", "the angle of the second rod, also from straight down and not from the first rod, positive to the right", Turn("l1 Sin[theta1], -l1 Cos[theta1]", "-Pi/2", "theta2 - Pi/2"))],
        letters: &[M1, M2, L1, L2, G], bodies: &[("m1", ["l1 Sin[theta1]", "-l1 Cos[theta1]", "0"]), ("m2", ["l1 Sin[theta1] + l2 Sin[theta2]", "-l1 Cos[theta1] - l2 Cos[theta2]", "0"])], rests: &["{0, 0}", "{0, Pi}", "{Pi, 0}", "{Pi, Pi}"],
        held: Some(("l1", "the first rod")), parts: &[Rod("0, 0", "l1 Sin[theta1], -l1 Cos[theta1]"), Rod("l1 Sin[theta1], -l1 Cos[theta1]", "l1 Sin[theta1] + l2 Sin[theta2], -l1 Cos[theta1] - l2 Cos[theta2]")], start: &[2.0, 2.4, 0.0, 0.0], ..NONE },
    Case { name: "triple pendulum", also: "three joined pendulums|three pendulums joined", title: "Three pendulums joined to each other",
        coords: &[("theta1", "the angle of the first rod from hanging straight down, positive to the right", Turn("0, 0", "-Pi/2", "theta1 - Pi/2")), ("theta2", "the angle of the second rod from straight down, positive to the right", Turn("l Sin[theta1], -l Cos[theta1]", "-Pi/2", "theta2 - Pi/2")), ("theta3", "the angle of the third rod from straight down, positive to the right", Turn("l Sin[theta1] + l Sin[theta2], -l Cos[theta1] - l Cos[theta2]", "-Pi/2", "theta3 - Pi/2"))],
        letters: &[M, L, G], bodies: &[("m", ["l Sin[theta1]", "-l Cos[theta1]", "0"]), ("m", ["l Sin[theta1] + l Sin[theta2]", "-l Cos[theta1] - l Cos[theta2]", "0"]), ("m", ["l Sin[theta1] + l Sin[theta2] + l Sin[theta3]", "-l Cos[theta1] - l Cos[theta2] - l Cos[theta3]", "0"])], rests: &["{0, 0, 0}"],
        taken: "all three rods and masses are the same, rods weigh nothing, and nothing rubs", parts: &[Rod("0, 0", "l Sin[theta1], -l Cos[theta1]"), Rod("l Sin[theta1], -l Cos[theta1]", "l Sin[theta1] + l Sin[theta2], -l Cos[theta1] - l Cos[theta2]"), Rod("l Sin[theta1] + l Sin[theta2], -l Cos[theta1] - l Cos[theta2]", "l Sin[theta1] + l Sin[theta2] + l Sin[theta3], -l Cos[theta1] - l Cos[theta2] - l Cos[theta3]")], start: &[1.5, 2.0, 2.5, 0.0, 0.0, 0.0], ..NONE },
    Case { name: "pendulum on a cart", also: "cart with a pendulum|cart pendulum|cart-pendulum|pendulum hanging from a cart|crane|pendulum with moving pivot|pendulum with a moving support|pendulum on a moving cart|pendulum attached to a cart|gantry crane", title: "A pendulum that hangs from a cart",
        coords: &[("x", "how far the cart is to the right of its first place", Way("0, 1/5", "x, 1/5")), ("theta", HANGING, Turn("x, 0", "-Pi/2", "theta - Pi/2"))], letters: &[letter("M", 2.0, "kg", "mass of the cart"), M, L, G], bodies: &[("M", ["x", "0", "0"]), ("m", ["x + l Sin[theta]", "-l Cos[theta]", "0"])], rests: &["{x, 0}", "{x, Pi}"],
        parts: &[Fixed("-3/2, 0", "3/2, 0"), Rod("x, 0", "x + l Sin[theta], -l Cos[theta]")], start: &[-0.4, 1.2, 0.0, 0.0], ..NONE },
    Case { name: "inverted pendulum on a cart", also: "inverted pendulum|cart pole|cart-pole|cartpole|cart pole system|pole on a cart|broomstick on a cart|segway|standing pendulum on a cart", title: "A pendulum that stands on a cart",
        coords: &[("x", "how far the cart is to the right of its first place", Way("0, -1/5", "x, -1/5")), ("theta", "the angle from standing straight up, positive to the right", Turn("x, 0", "Pi/2", "Pi/2 - theta"))], letters: &[letter("M", 2.0, "kg", "mass of the cart"), M, L, G], bodies: &[("M", ["x", "0", "0"]), ("m", ["x + l Sin[theta]", "l Cos[theta]", "0"])], rests: &["{x, 0}", "{x, Pi}"],
        parts: &[Fixed("-3/2, 0", "3/2, 0"), Rod("x, 0", "x + l Sin[theta], l Cos[theta]")], start: &[0.0, 0.1, 0.0, 0.0], ..NONE },
    Case { name: "pendulum with a shaken support", also: "kapitza pendulum|kapitza's pendulum|pendulum with vibrating support|inverted pendulum with a shaken support|inverted pendulum with a vibrating support|pendulum with a vibrating support|pendulum with vibrating pivot|vibrating pendulum|pendulum with an oscillating support", title: "A pendulum whose support is shaken up and down",
        coords: &[("theta", HANGING, Turn("0, a Cos[w t]", "-Pi/2", "theta - Pi/2"))], letters: &[M, L, G, letter("a", 0.1, "m", "how far the support goes up and down"), letter("w", 60.0, "rad/s", "angular speed of the shaking")], bodies: &[("m", ["l Sin[theta]", "a Cos[w t] - l Cos[theta]", "0"])],
        parts: &[Rod("0, a Cos[w t]", "l Sin[theta], a Cos[w t] - l Cos[theta]")], start: &[2.9, 0.0], seconds: 5.0, ..NONE },
    Case { name: "two coupled masses", also: "coupled masses|two masses three springs|2 masses 3 springs|two masses and three springs|two masses with three springs|two coupled oscillators|coupled oscillators|two masses between walls|two mass three spring system|two masses connected by springs|coupled springs|two coupled springs|coupled harmonic oscillators|two coupled harmonic oscillators|coupled oscillator|3 springs 2 masses|2 masses 3 springs|two masses coupled by a spring", title: "Two masses between two walls, joined by springs",
        coords: &[("x1", "how far the first mass is to the right of rest", Way("-1/2, -1/3", "-1/2 + x1, -1/3")), ("x2", "how far the second mass is to the right of rest", Way("1/2, -1/3", "1/2 + x2, -1/3"))], letters: &[M, letter("k", 10.0, "N/m", "stiffness of the outer springs"), letter("kc", 3.0, "N/m", "stiffness of the middle spring")],
        bodies: &[("m", ["-1/2 + x1", "0", "0"]), ("m", ["1/2 + x2", "0", "0"])], heavy: false, stored: "k x1^2/2 + kc (x2 - x1)^2/2 + k x2^2/2", rests: &["{0, 0}"], taken: "both masses are equal, each has a spring k to its wall, and kc is the spring between them. Springs weigh nothing, and nothing rubs",
        parts: &[Spring("-3/2, 0", "-1/2 + x1, 0"), Spring("-1/2 + x1, 0", "1/2 + x2, 0"), Spring("1/2 + x2, 0", "3/2, 0"), Fixed("-3/2, -1/4", "-3/2, 1/4"), Fixed("3/2, -1/4", "3/2, 1/4")], start: &[0.3, 0.0, 0.0, 0.0], ..NONE },
    Case { name: "three coupled masses", also: "three masses four springs|three masses and four springs|three masses with four springs|three coupled oscillators|three masses between walls|three masses connected by springs", title: "Three masses between two walls, joined by springs",
        coords: &[("x1", "how far the first mass is to the right of rest", Way("-1, -1/3", "-1 + x1, -1/3")), ("x2", "how far the second mass is to the right of rest", Way("0, -1/3", "x2, -1/3")), ("x3", "how far the third mass is to the right of rest", Way("1, -1/3", "1 + x3, -1/3"))], letters: &[M, K],
        bodies: &[("m", ["-1 + x1", "0", "0"]), ("m", ["x2", "0", "0"]), ("m", ["1 + x3", "0", "0"])], heavy: false, stored: "k (x1^2 + (x2 - x1)^2 + (x3 - x2)^2 + x3^2)/2", rests: &["{0, 0, 0}"], taken: "all masses and all four springs are equal. Springs weigh nothing, and nothing rubs",
        parts: &[Spring("-2, 0", "-1 + x1, 0"), Spring("-1 + x1, 0", "x2, 0"), Spring("x2, 0", "1 + x3, 0"), Spring("1 + x3, 0", "2, 0"), Fixed("-2, -1/4", "-2, 1/4"), Fixed("2, -1/4", "2, 1/4")], start: &[0.4, 0.0, 0.0, 0.0, 0.0, 0.0], ..NONE },
    Case { name: "two masses joined by a spring", also: "two masses on a spring|two masses and a spring|two masses and one spring|two masses connected by a spring|two free masses joined by a spring|diatomic molecule|two atoms joined by a spring", title: "Two free masses joined by a spring",
        coords: &[("x1", "how far the first mass is to the right of its first place", Way("-1/2, -1/3", "-1/2 + x1, -1/3")), ("x2", "how far the second mass is to the right of its first place", Way("1/2, -1/3", "1/2 + x2, -1/3"))], letters: &[M1, M2, K],
        bodies: &[("m1", ["-1/2 + x1", "0", "0"]), ("m2", ["1/2 + x2", "0", "0"])], heavy: false, stored: "k (x2 - x1)^2/2", rests: &["{x1, x1}"], taken: SPRINGS, parts: &[Spring("-1/2 + x1, 0", "1/2 + x2, 0")], start: &[-0.2, 0.2, 0.0, 0.0], ..NONE },
    Case { name: "coupled pendulums", also: "two coupled pendulums|two pendulums joined by a spring|pendulums coupled by a spring|two pendulums connected by a spring|two pendulums coupled by a spring", title: "Two pendulums side by side, joined by a spring",
        coords: &[("theta1", "the angle of the left pendulum from hanging straight down, positive to the right", Turn("-1/2, 0", "-Pi/2", "theta1 - Pi/2")), ("theta2", "the angle of the right pendulum from hanging straight down, positive to the right", Turn("1/2, 0", "-Pi/2", "theta2 - Pi/2"))], letters: &[M, L, letter("k", 1.0, "N/m", "stiffness"), G],
        bodies: &[("m", ["-1/2 + l Sin[theta1]", "-l Cos[theta1]", "0"]), ("m", ["1/2 + l Sin[theta2]", "-l Cos[theta2]", "0"])], stored: "k l^2 (Sin[theta2] - Sin[theta1])^2/2", rests: &["{0, 0}"], taken: "both pendulums are equal, and the spring joins the two masses. It is loose when both hang straight down, and only its stretch to the side is counted, which is right for angles that are not large",
        parts: &[Rod("-1/2, 0", "-1/2 + l Sin[theta1], -l Cos[theta1]"), Rod("1/2, 0", "1/2 + l Sin[theta2], -l Cos[theta2]"), Spring("-1/2 + l Sin[theta1], -l Cos[theta1]", "1/2 + l Sin[theta2], -l Cos[theta2]"), Fixed("-1, 0", "1, 0")], start: &[0.4, 0.0, 0.0, 0.0], seconds: 30.0, ..NONE },
    Case { name: "bead on a turning hoop", also: "bead on rotating hoop|bead on a rotating hoop|bead on a spinning hoop|bead on a hoop|bead on a rotating ring|bead on a rotating circular hoop|bead on a rotating wire hoop|rotating hoop|turning hoop|bead on a spinning ring|mass on a rotating hoop", title: "A bead on a hoop that turns around its upright diameter",
        coords: &[("theta", "the angle of the bead from the lowest point of the hoop, positive to the right", Turn("0, 0", "-Pi/2", "theta - Pi/2"))], letters: &[M, RADIUS, letter("w", 4.0, "rad/s", "angular speed of the hoop"), G], bodies: &[("m", ["R Sin[theta] Cos[w t]", "-R Cos[theta]", "R Sin[theta] Sin[w t]"])],
        rests: &["{0}", "{ArcCos[g/(R w^2)]}", "{Pi}"], taken: "a motor keeps the hoop turning with the angular speed w, whatever the bead does, and nothing rubs", parts: &[Ring("0, 0", "R")], start: &[0.3, 0.0], ..NONE },
    Case { name: "bead on a turning rod", also: "bead on a rotating rod|bead on a rotating wire|bead on a spinning rod|bead on a turning wire|bead on a spinning wire|bead on a rotating horizontal rod", title: "A bead on a straight rod that turns flat above the ground",
        coords: &[("r", "the distance of the bead from the axis", Way("0, 0", "r Cos[w t], r Sin[w t]"))], letters: &[M, letter("w", 1.0, "rad/s", "angular speed of the rod")], bodies: &[("m", ["r Cos[w t]", "r Sin[w t]", "0"])], heavy: false, rests: &["{0}"], taken: "a motor keeps the rod turning with the angular speed w, whatever the bead does, and nothing rubs", parts: &[Rod("-3 Cos[w t], -3 Sin[w t]", "3 Cos[w t], 3 Sin[w t]")], start: &[0.2, 0.0], seconds: 3.0, ..NONE },
    Case { name: "atwood machine", also: "atwood's machine|atwoods machine|two masses over a pulley|two masses on a pulley|two weights over a pulley", title: "Two masses on a string over a pulley",
        coords: &[("x", "how far the first mass is below its first place", Way("-3/4, -1", "-3/4, -1 - x"))], letters: &[letter("m1", 1.2, "kg", "first mass"), M2, G], bodies: &[("m1", ["-1/2", "-1 - x", "0"]), ("m2", ["1/2", "-1 + x", "0"])],
        taken: "the string does not stretch, string and pulley weigh nothing, and nothing rubs", parts: &[Rod("-1/2, 0", "-1/2, -1 - x"), Rod("1/2, 0", "1/2, -1 + x"), Ring("0, 0", "1/2")], start: &[0.0, 0.0], seconds: 1.0, ..NONE },
    Case { name: "block pulled by a hanging mass", also: "mass on a table with a hanging mass|block on a table and hanging mass|block on a table with a hanging mass|mass on a table pulled by a hanging mass|block on table connected to hanging mass|half atwood machine|modified atwood machine", title: "A block on a smooth table, pulled by a hanging mass",
        coords: &[("x", "how far the block has come towards the edge, which is as far as the hanging mass has sunk", Way("-3/2, 1/3", "-3/2 + x, 1/3"))], letters: &[letter("m1", 2.0, "kg", "mass of the block"), letter("m2", 1.0, "kg", "hanging mass"), G], bodies: &[("m1", ["-3/2 + x", "0", "0"]), ("m2", ["1/5", "-1/2 - x", "0"])],
        taken: "the string does not stretch, string and pulley weigh nothing, and nothing rubs", parts: &[Fixed("-2, -1/8", "0, -1/8"), Fixed("0, -1/8", "0, -2"), Rod("-3/2 + x, 0", "1/5, 0"), Rod("1/5, 0", "1/5, -1/2 - x")], start: &[0.0, 0.0], seconds: 0.8, ..NONE },
    Case { name: "double atwood machine", also: "compound atwood machine|atwood machine with two pulleys", title: "A mass, and a second pulley with two masses",
        coords: &[("x", "how far the first mass is below its first place", Way("-1, -2", "-1, -2 - x")), ("y", "how far the second mass is below its first place, seen from the second pulley", Way("0, -2 + x", "0, -2 + x - y"))], letters: &[letter("m1", 3.0, "kg", "mass alone on one side"), letter("m2", 2.0, "kg", "first mass on the second pulley"), letter("m3", 1.0, "kg", "second mass on the second pulley"), G],
        bodies: &[("m1", ["-3/4", "-2 - x", "0"]), ("m2", ["1/4", "-2 + x - y", "0"]), ("m3", ["5/4", "-2 + x + y", "0"])], taken: "strings do not stretch, strings and pulleys weigh nothing, and nothing rubs", parts: &[Rod("-3/4, 0", "-3/4, -2 - x"), Rod("3/4, 0", "3/4, -1 + x"), Rod("1/4, -1 + x", "1/4, -2 + x - y"), Rod("5/4, -1 + x", "5/4, -2 + x + y"), Ring("0, 0", "3/4"), Ring("3/4, -1 + x", "1/2")], start: &[0.0, 0.0, 0.0, 0.0], seconds: 0.6, ..NONE },
    Case { name: "swinging atwood machine", also: "swinging atwood's machine", title: "Two masses over a pulley, of which one swings",
        coords: &[("r", "the length of string on the side that swings", Way("1/2, 0", "1/2 + r Sin[theta], -r Cos[theta]")), ("theta", HANGING, Turn("1/2, 0", "-Pi/2", "theta - Pi/2"))], letters: &[letter("M", 3.0, "kg", "mass that hangs still"), M, G], bodies: &[("M", ["-1/2", "r - 3", "0"]), ("m", ["1/2 + r Sin[theta]", "-r Cos[theta]", "0"])],
        taken: "the string does not stretch, string and pulleys weigh nothing, and nothing rubs", parts: &[Rod("-1/2, 0", "-1/2, r - 3"), Rod("-1/2, 0", "1/2, 0"), Rod("1/2, 0", "1/2 + r Sin[theta], -r Cos[theta]")], start: &[1.0, 1.2, 0.0, 0.0], ..NONE },
    Case { name: "planet", also: "kepler problem|central force|satellite|planet around a star|planet around the sun|two body problem|two-body problem|orbit|body in a central force|particle in a central field|particle in a central force field|particle in a central force|satellite in orbit|planetary motion|gravity orbit", title: "A planet around a star that stands still",
        coords: &[("r", "the distance from the star", Way("0, 0", "r Cos[phi], r Sin[phi]")), ("phi", "the angle around the star, positive against the clock", Turn("0, 0", "0", "phi"))], letters: &[M, letter("mu", 1.0, "m^3/s^2", "G times the mass of the star")], bodies: &[("m", ["r Cos[phi]", "r Sin[phi]", "0"])], heavy: false, stored: "-mu m/r",
        taken: "the star is so heavy that it stands still, both are points, and nothing else pulls. mu is G times the mass of the star", parts: &[], start: &[1.0, 0.0, 0.0, 1.2], seconds: 25.0, ..NONE },
    Case { name: "free particle", also: "particle without forces|free particle in a plane", title: "A mass that nothing pulls", coords: &[("x", "how far it is to the right", Way("0, 0", "x, 0")), ("y", "how far it is upwards", Way("x, 0", "x, y"))], letters: &[M], bodies: &[("m", ["x", "y", "0"])], heavy: false, taken: "nothing pulls or rubs", start: &[0.0, 0.0, 1.0, 0.5], seconds: 5.0, ..NONE },
    Case { name: "thrown ball", also: "projectile|projectile motion|thrown mass|particle in a gravitational field|particle in gravity|projectile without air resistance", title: "A thrown mass", coords: &[("x", "how far it is to the right", Way("0, 0", "x, 0")), ("y", "how far it is above the ground", Way("x, 0", "x, y"))], letters: &[M, G], bodies: &[("m", ["x", "y", "0"])], taken: "there is no air, and the weight is the same everywhere", parts: &[Fixed("0, 0", "10, 0")], start: &[0.0, 0.0, 7.0, 7.0], seconds: 1.4, ..NONE },
    Case { name: "falling body", also: "free fall|falling mass|falling particle|body in free fall|falling ball", title: "A falling mass", coords: &[("y", "how far it is above the ground", Way("0, 0", "0, y"))], letters: &[M, G], bodies: &[("m", ["0", "y", "0"])], taken: "there is no air, and the weight is the same everywhere", parts: &[Fixed("-1, 0", "1, 0")], start: &[5.0, 0.0], seconds: 1.0, ..NONE },
    Case { name: "block on a slope", also: "block on an incline|block on an inclined plane|mass on an incline|sliding block|block sliding down an incline|block sliding down a slope|inclined plane|mass on an inclined plane|particle on an inclined plane|block sliding down an inclined plane", title: "A block that slides down a smooth slope",
        coords: &[("s", "how far it has come down the slope", Way("0, 1/5", "s Cos[a], 1/5 - s Sin[a]"))], letters: &[M, letter("a", 0.5, "rad", "angle of the slope"), G], bodies: &[("m", ["s Cos[a]", "-s Sin[a]", "0"])], taken: "nothing rubs", parts: &[Fixed("0, -1/8", "3 Cos[a], -3 Sin[a] - 1/8")], start: &[0.0, 0.0], seconds: 1.0, ..NONE },
    Case { name: "rolling cylinder", also: "cylinder rolling down an incline|ball rolling down an incline|rolling ball|rolling disk|rolling wheel|disk rolling down an incline|sphere rolling down an incline|cylinder rolling down a slope|hoop rolling down an incline|cylinder on an incline|rolling cylinder on an incline|ball rolling down a slope|rolling without slipping", title: "A round body that rolls down a slope",
        coords: &[("s", "how far it has come down the slope", Way("0, R + 1/5", "s Cos[a], R + 1/5 - s Sin[a]"))], letters: &[M, letter("J", 0.02, "kg m^2", "moment of inertia about its middle"), letter("R", 0.2, "m", "radius"), letter("a", 0.5, "rad", "angle of the slope"), G], bodies: &[("m", ["s Cos[a]", "-s Sin[a]", "0"])], turning: "J (s'/R)^2/2",
        taken: "it rolls and does not slip, so that it turns by s/R. J is the moment of inertia: m R^2/2 for a full cylinder, 2 m R^2/5 for a full ball, m R^2 for a hoop", parts: &[Fixed("0, 0 - R", "3 Cos[a], -3 Sin[a] - R"), Ring("s Cos[a], -s Sin[a]", "R")], start: &[0.0, 0.0], seconds: 1.0, ..NONE },
    Case { name: "block on a movable wedge", also: "block sliding on a wedge|block sliding down a wedge that can move|block sliding down a movable wedge|block sliding down a wedge that is free to move|block on a wedge|mass on a moving wedge|block on a sliding wedge|wedge and block|block sliding on a movable wedge|sliding block on a wedge", title: "A block that slides on a wedge, which slides on the ground",
        coords: &[("x", "how far the wedge is to the right of its first place", Way("0, -9/5", "x, -9/5")), ("s", "how far the block has come down the wedge", Way("x, 1/5", "x + s Cos[a], 1/5 - s Sin[a]"))], letters: &[letter("M", 3.0, "kg", "mass of the wedge"), letter("m", 1.0, "kg", "mass of the block"), letter("a", 0.6, "rad", "angle of the wedge"), G],
        bodies: &[("M", ["x", "-3/2", "0"]), ("m", ["x + s Cos[a]", "-s Sin[a]", "0"])], taken: "nothing rubs", parts: &[Fixed("-3/2, -8/5", "3, -8/5"), Rod("x, -1/8", "x, -8/5"), Rod("x, -1/8", "x + (3/2) Cos[a]/Sin[a], -8/5")], start: &[0.0, 0.0, 0.0, 0.0], seconds: 0.8, ..NONE },
    Case { name: "spherical pendulum", also: "pendulum in space|pendulum in three dimensions|3d pendulum|pendulum in 3d", title: "A pendulum that may swing to all sides",
        coords: &[("theta", "the angle from hanging straight down, from 0 to Pi", Turn("0, 0", "-Pi/2", "-Pi/2 + theta")), ("phi", "the angle around the upright line, positive against the clock when seen from above", Way("0, -l Cos[theta]", "l Sin[theta] Cos[phi], -l Cos[theta]"))], letters: &[M, L, G], bodies: &[("m", ["l Sin[theta] Cos[phi]", "-l Cos[theta]", "-l Sin[theta] Sin[phi]"])],
        held: Some(("l", "the rod")), parts: &[Rod("0, 0", "l Sin[theta] Cos[phi], -l Cos[theta]")], start: &[1.0, 0.0, 0.0, 2.0], ..NONE },
    Case { name: "mass on a ball", also: "mass sliding off a sphere|particle sliding off a sphere|mass sliding down a sphere|block sliding off a hemisphere|particle on a sphere|particle sliding on a sphere|mass sliding on a sphere|mass on top of a sphere|particle sliding down a hemisphere", title: "A mass that slides down a smooth ball",
        coords: &[("theta", "the angle from the highest point, positive to the right", Turn("0, 0", "Pi/2", "Pi/2 - theta"))], letters: &[M, RADIUS, G], bodies: &[("m", ["R Sin[theta]", "R Cos[theta]", "0"])], rests: &["{0}"], held: Some(("R", "the ball")), taken: "nothing rubs, and the mass still touches the ball. When the force of the ball has gone down to 0, it leaves the ball, and these equations end", parts: &[Ring("0, 0", "R")], start: &[0.2, 0.0], seconds: 0.8, ..NONE },
    Case { name: "charge in a magnetic field", also: "charged particle in a magnetic field|electron in a magnetic field|charged particle in magnetic field|particle in a magnetic field", title: "A charge in an even magnetic field",
        coords: &[("x", "how far it is to the right", Way("0, 0", "x, 0")), ("y", "how far it is upwards", Way("x, 0", "x, y"))], letters: &[M, letter("q", 1.0, "C", "charge"), letter("B", 2.0, "T", "magnetic field, towards the reader")], bodies: &[("m", ["x", "y", "0"])], heavy: false, other: "q B (x y' - y x')/2", taken: "the field is the same everywhere and points towards the reader, there is no other force, and the charge is much slower than light", start: &[0.0, 0.0, 1.0, 0.0], seconds: 6.0, ..NONE },
    Case { name: "spinning top", also: "heavy top|symmetric top|heavy symmetric top|gyroscope|lagrange top|symmetrical top", title: "A top that spins on its tip",
        coords: &[("theta", "how far its axis leans from straight up", Turn("0, 0", "Pi/2", "Pi/2 - theta")), ("phi", "how far its axis has gone around the upright line", Way("0, l Cos[theta]", "l Sin[theta] Cos[phi], l Cos[theta]")), ("psi", "how far it has turned around its own axis", Turn("l Sin[theta] Cos[phi], l Cos[theta]", "0", "psi"))], letters: &[M, letter("l", 0.05, "m", "distance from the tip to the centre of mass"), letter("Ja", 0.0004, "kg m^2", "moment of inertia across the axis, about the tip"), letter("Jc", 0.0002, "kg m^2", "moment of inertia about its axis"), G],
        bodies: &[], turning: "Ja (theta'^2 + Sin[theta]^2 phi'^2)/2 + Jc (psi' + Cos[theta] phi')^2/2", stored: "m g l Cos[theta]", taken: "the tip stays where it is and does not rub, and the top is equally wide on all sides", parts: &[Rod("0, 0", "l Sin[theta] Cos[phi], l Cos[theta]")], start: &[0.4, 0.0, 0.0, 0.0, 0.0, 150.0], seconds: 2.0, ..NONE },
];
/// The names and the other names by themselves. "Mass of Jupiter" asks whether it is one of them, and in the browser the
/// whole list, 28 kB, would come with that question.
static NAMES: [(&str, &str); CASES.len()] = {
    let (mut v, mut k) = ([("", ""); CASES.len()], 0);
    while k < v.len() { v[k] = (CASES[k].name, CASES[k].also); k += 1 }
    v
};
/// The name in the list of what is called so.
pub fn named(t: &str) -> Option<&'static str> {
    let t = fold(t.trim().trim_end_matches(['?', '.'])).replace('\u{2019}', "'").replace("rotating", "turning").replace("spinning top", "top that spins");
    let t = t.trim_start_matches("the ").trim_start_matches("an ").trim_start_matches("a ").trim();
    let same = |n: &str| n.replace("rotating", "turning").replace("spinning top", "top that spins") == t;
    NAMES.iter().find(|c| same(c.0) || c.1.split('|').any(same)).map(|c| c.0)
}
pub fn of(e: &Expr) -> Option<&'static Case> {
    CASES.iter().find(|c| e.as_str() == Some(c.name))
}
/// Every name, for the table by which a question finds its reader.
pub fn names(f: &mut dyn FnMut(&str)) {
    for c in &NAMES { f(c.0); c.1.split('|').for_each(&mut *f); }
}
