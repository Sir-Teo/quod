//! The words of this subject, each in a few plain sentences with something to try.
use quod_area::{fold, Cx, No, Out, R};
use quod_expr::Expr;

const TERMS: &[(&str, &str)] = &[
    ("lagrangian|lagrangian function|the lagrangian|lagrange function", "The Lagrangian L is the energy of motion less the stored energy, L = T - V, written in any coordinates that say where everything is. From it alone the equations of motion follow, one for each coordinate. Try: lagrangian of a pendulum"),
    ("lagrangian mechanics|lagrange mechanics|lagrange method|lagrange's method|lagrangian method|lagrange's equations|lagrange equations|lagrange equation|euler-lagrange equation|euler lagrange equation|euler-lagrange equations|euler lagrange equations", "Write the energy of motion T and the stored energy V in coordinates that suit the thing, and take L = T - V. Then for each coordinate q: the rate of change of dL/dq' equals dL/dq. The forces in rods and rails never appear, which is why this is shorter than Newton's way. Try: equations of motion of a pendulum on a cart"),
    ("hamiltonian|hamiltonian function|hamilton function|hamilton's function|hamiltonian in classical mechanics", "The Hamiltonian H says the same as the Lagrangian, in places q and momenta p in place of places and speeds. Where nothing turns or drives the system from outside, H is its energy T + V. Try: hamiltonian of a pendulum"),
    ("hamiltonian mechanics|hamilton's equations|hamilton equations|canonical equations", "With places q and momenta p, everything follows from one function H: q' = dH/dp and p' = -dH/dq. In place of one equation with accelerations there are two with rates only, which is what a phase portrait shows. Try: hamilton's equations of a mass on a spring"),
    ("lagrangian vs hamiltonian|lagrangian and hamiltonian|hamiltonian vs lagrangian|difference between lagrangian and hamiltonian|difference between the lagrangian and the hamiltonian", "Both hold the same knowledge. The Lagrangian L = T - V is written in places and speeds and gives one equation with an acceleration for each coordinate. The Hamiltonian is written in places and momenta, is mostly the energy T + V, and gives twice as many equations with rates only"),
    ("principle of least action|least action|least action principle|hamilton's principle|principle of stationary action|stationary action", "Of all ways between two places in a given time, a thing takes the one for which the sum of T - V over the time does not change when the way is bent a little. Often it is the smallest sum, but not always, so stationary is the better word. The equations of Lagrange say the same at every moment"),
    ("noether's theorem|noethers theorem|noether theorem|theorem of noether", "What may be changed without anybody noticing means that something is kept. If it does not matter when, energy is kept; if it does not matter where, momentum; if it does not matter in which direction, the momentum of turning. Try: conserved quantities of a spherical pendulum"),
    ("generalized coordinate|generalized coordinates|generalised coordinates|generalised coordinate", "Any numbers that say where everything is: the angle of a pendulum does it better than x and y, because x and y depend on each other when the length is fixed. As few as possible is best, and then there is one equation for each"),
    ("constraint|constraints in mechanics|holonomic constraint|holonomic constraints|holonomic|mechanical constraint", "A constraint is a rule that the way must keep to: the rod has a fixed length, the bead stays on the wire. If it can be written as an equation between places and time it is called holonomic, and it can be built into the coordinates. A wheel that rolls and may be steered has a rule for speeds, which cannot"),
    ("lagrange multiplier in mechanics|lagrange multipliers in mechanics|force of constraint|constraint force|constraint forces|forces of constraint", "A force that holds a rule, such as the pull in a rod. To find it, let the length go and add a term: a multiplier times the rule. The multiplier is the force. Try: tension in the rod of a pendulum"),
    ("degree of freedom in mechanics|degrees of freedom in mechanics|mechanical degrees of freedom", "How many numbers say where everything is: 1 for a pendulum, 2 for a double pendulum, 6 for a body in space. Try: degrees of freedom of a double pendulum"),
    ("normal mode|normal modes|mode of oscillation|modes of oscillation|modes of vibration|eigenmode|eigenmodes", "A way of swinging in which everything goes at one single frequency. Coupled things have as many of them as they have coordinates, and every small motion is a mixture of them. Try: modes of two coupled masses"),
    ("conjugate momentum|generalized momentum|canonical momentum|generalised momentum", "The momentum that belongs to a coordinate is the derivative of L by its speed. For a place it is mass times speed, for an angle the momentum of turning. If the coordinate itself does not stand in L, this momentum is kept"),
    ("cyclic coordinate|ignorable coordinate|cyclic coordinates|ignorable coordinates", "A coordinate that does not stand in L, although its speed may. Then the momentum that belongs to it is kept for ever. The angle of a planet around its star is one: that is Kepler's second law"),
    ("phase space", "The space of all places and all momenta or speeds. One point of it is everything there is to know about a system at a moment, and from there its way is settled. For a pendulum it is a plane"),
    ("why is the double pendulum chaotic|is a double pendulum chaotic|double pendulum chaos|why is a double pendulum chaotic|is the double pendulum chaotic", "Its equations are exact and nothing in them is left to chance. But the smallest difference at the beginning grows again and again by the same factor, so that after some swings two double pendulums that were started alike do something different. Small swings stay regular. Try: simulate a double pendulum"),
    ("when is the kapitza pendulum stable upside down|kapitza pendulum when is it stable upside down|when is kapitza's pendulum stable|when is the kapitza pendulum stable|stability of the kapitza pendulum|kapitza pendulum stability|kapitza stability|why does the kapitza pendulum stand upside down", "Shaken fast enough, a pendulum stands on its head: where the support goes a up and a down with the angular speed w, upside down is stable as long as (a w)^2 > 2 g l. This holds for a small beside the length l and w far above the pendulum's own speed; shaken too hard it falls again. With l = 1 m and a = 5 cm it takes about 89 rad/s, 14 times a second. Try: animate a kapitza pendulum"),
    ("when does the bead leave the bottom of the hoop|when does a bead leave the bottom of a rotating hoop|when does the bead rise on the hoop", "As soon as the hoop turns faster than w = Sqrt[g/R]. Slower than that the bottom is stable; faster, the bead goes to the angle with cos theta = g/(R w^2), on either side. The mass does not matter. For a hoop of 1 m radius it is 3.13 rad/s. Try: bead on a hoop of radius 1 m turning at 5 rad/s"),
    ("degrees of freedom of a rigid body|how many degrees of freedom does a rigid body have|rigid body degrees of freedom", "6 in space: three numbers say where it is, and three angles how it is turned. In a plane there are 3, two places and one angle, and 3 for a body that is held at one point"),
    ("why does a pendulum lose energy|why does a pendulum stop|why do pendulums stop|why does a pendulum slow down", "The air holds it back and the place where it hangs rubs a little. Both turn energy of motion into heat, so every swing is a bit smaller than the one before. Without them energy would be kept and it would swing for ever. Try: animate a damped pendulum"),
    ("friction in the lagrangian|lagrangian with friction|friction in lagrangian mechanics|rayleigh dissipation function|rayleigh's dissipation function|dissipation function", "Friction does not fit into L = T - V. For friction in proportion to the speed there is a second function beside L, that of Rayleigh: D = b q'^2/2, and its derivative by the speed joins the equation of motion. Try: equations of motion of a damped pendulum"),
    ("tennis racket theorem|dzhanibekov effect|intermediate axis theorem|tennis racket effect", "A body with three different moments of inertia spins steadily around the axes with the largest and with the smallest one. Around the one between, the smallest tilt grows and the body turns over again and again. Try: spin stability of moments 1, 2, 3"),
];
fn key(t: &str) -> &str {
    t.split('|').next().unwrap_or(t)
}
pub fn names(f: &mut dyn FnMut(&str)) {
    TERMS.iter().flat_map(|t| t.0.split('|')).for_each(f);
}
pub fn term(t: &str) -> Option<Expr> {
    let t = fold(t.trim().trim_end_matches(['?', '.'])).replace('\u{2019}', "'");
    let t = t.trim_start_matches("a ").trim_start_matches("an ").trim_start_matches("the ").trim_end_matches(" in physics").trim_end_matches(" in mechanics").trim_end_matches(" in classical mechanics").trim();
    TERMS.iter().find(|x| x.0.split('|').any(|n| n == t || n.trim_end_matches(" in mechanics") == t && t.starts_with("lagrange mult"))).map(|x| Expr::str(key(x.0)))
}
/// Typed alone, only words that mean this subject and no other: a constraint is also one of a program.
pub fn alone(t: &str) -> Option<Expr> {
    let low = fold(t.trim());
    if low.starts_with("constraint") && !low.contains("force") || low.starts_with("lagrange multiplier") && !low.contains("mechanics") { return None }
    term(t).map(|w| Expr::call("MechanicsTerm", vec![w]))
}
pub fn is_alone(e: &Expr) -> bool {
    e.args_of("MechanicsTerm").is_some_and(|a| a.len() == 1 && is_term(&a[0]))
}
pub fn is_term(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| TERMS.iter().any(|x| key(x.0) == t))
}
pub fn explain(cx: &mut Cx, a: &[Expr]) -> R {
    match a[0].as_str().and_then(|t| TERMS.iter().find(|x| key(x.0) == t)) {
        Some(t) => { cx.spend(1)?; Ok(Out::Done(Expr::str(t.1))) }
        None => cx.refuse(No::Input, "This word is not explained here"),
    }
}
