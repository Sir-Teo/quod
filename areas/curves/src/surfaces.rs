//! Surfaces with a name, drawn with three coordinates that depend on two letters.
use crate::tool::*;
use quod_area::{Cx, R};
use quod_expr::Expr;

struct Surface {
    name: &'static str,
    also: &'static str,
    /// Points for u and v, and from where to where they go.
    at: &'static str,
    u: [&'static str; 2],
    v: [&'static str; 2],
    /// An equation in x, y and z, where there is a short one.
    eq: &'static str,
    facts: &'static [(&'static str, &'static str)],
    say: &'static str,
}
macro_rules! surface {
    ($n:literal, $also:literal, $at:literal, [$a:literal, $b:literal], [$c:literal, $d:literal], $eq:literal, $facts:expr, $say:literal) => {
        Surface { name: $n, also: $also, at: $at, u: [$a, $b], v: [$c, $d], eq: $eq, facts: $facts, say: $say }
    };
}
const SURFACES: &[Surface] = &[
    surface!("Möbius strip", "mobius band|moebius strip|moebius band|mobius loop", "{(1 + v Cos[u/2]/2) Cos[u], (1 + v Cos[u/2]/2) Sin[u], v Sin[u/2]/2}", ["0", "2 Pi"], ["-1", "1"], "", &[("sides", "1"), ("edges", "1"), ("Euler characteristic", "0")], "A strip that is closed after half a twist. It has one side and one edge: a line along its middle comes back on the other face"),
    surface!("Klein bottle", "klein bottle surface|kleins bottle", "{(2 + Cos[u/2] Sin[v] - Sin[u/2] Sin[2 v]) Cos[u], (2 + Cos[u/2] Sin[v] - Sin[u/2] Sin[2 v]) Sin[u], Sin[u/2] Sin[v] + Cos[u/2] Sin[2 v]}", ["0", "2 Pi"], ["0", "2 Pi"], "", &[("sides", "1"), ("edges", "0"), ("Euler characteristic", "0")], "A closed surface without inside and outside. In space it has to go through itself; this is its form as a figure eight that turns, and not the one that looks like a bottle"),
    surface!("catenoid", "catenoid surface|soap film between two rings", "{Cosh[v] Cos[u], Cosh[v] Sin[u], v}", ["0", "2 Pi"], ["-1.5", "1.5"], "x^2 + y^2 == Cosh[z]^2", &[("mean curvature", "0")], "A catenary turned around a line. A soap film between two rings has this form"),
    surface!("helicoid", "helicoid surface|spiral ramp|screw surface", "{v Cos[u], v Sin[u], u/2}", ["-2 Pi", "2 Pi"], ["-1.5", "1.5"], "x Sin[2 z] == y Cos[2 z]", &[("mean curvature", "0")], "A line that turns while it rises, like a spiral ramp. A soap film can have this form as well"),
    surface!("hyperboloid of one sheet", "hyperboloid|one sheeted hyperboloid|cooling tower shape|cooling tower", "{Cosh[v] Cos[u], Cosh[v] Sin[u], Sinh[v]}", ["0", "2 Pi"], ["-1.3", "1.3"], "x^2 + y^2 - z^2 == 1", &[], "Straight lines lie in it, two through every point, so it can be built from straight beams, as cooling towers are"),
    surface!("hyperboloid of two sheets", "two sheeted hyperboloid", "{Sinh[v] Cos[u], Sinh[v] Sin[u], Cosh[v]}", ["0", "2 Pi"], ["0", "1.6"], "z^2 - x^2 - y^2 == 1", &[], "The picture has the upper of its two sheets"),
    surface!("hyperbolic paraboloid", "saddle|saddle surface|pringle shape|pringles shape", "{u, v, u^2 - v^2}", ["-1", "1"], ["-1", "1"], "z == x^2 - y^2", &[], "A saddle: up in one direction and down in the other. Straight lines lie in it, two through every point"),
    surface!("monkey saddle", "monkey saddle surface", "{u, v, u^3 - 3 u v^2}", ["-1", "1"], ["-1", "1"], "z == x^3 - 3 x y^2", &[], "A saddle with a third way down, for the tail"),
    surface!("paraboloid", "elliptic paraboloid|circular paraboloid|satellite dish shape", "{v Cos[u], v Sin[u], v^2}", ["0", "2 Pi"], ["0", "1.4"], "z == x^2 + y^2", &[], "A parabola turned around its axis: a mirror of this form collects light in one point"),
    surface!("Gabriel's horn", "gabriel horn|torricellis trumpet|torricelli trumpet|gabriels trumpet", "{v, Cos[u]/v, Sin[u]/v}", ["0", "2 Pi"], ["1", "8"], "y^2 + z^2 == 1/x^2", &[("volume", "Pi"), ("area", "Infinity")], "The curve 1/x from 1 on, turned around the axis. It holds a finite volume and has no finite surface"),
    surface!("pseudosphere", "tractricoid|pseudosphere surface", "{Sech[v] Cos[u], Sech[v] Sin[u], v - Tanh[v]}", ["0", "2 Pi"], ["-3", "3"], "", &[("area", "4 Pi"), ("volume", "2 Pi/3"), ("curvature", "-1")], "A tractrix turned around its line. It curves as much everywhere as a sphere of the radius 1, but the other way"),
    surface!("Enneper surface", "ennepers surface|enneper minimal surface", "{u - u^3/3 + u v^2, v - v^3/3 + v u^2, u^2 - v^2}", ["-1.6", "1.6"], ["-1.6", "1.6"], "", &[("mean curvature", "0")], "A surface that is as small as it can be near every point, like a soap film, and goes through itself"),
    surface!("Dini's surface", "dini surface|twisted pseudosphere", "{Cos[u] Sin[v], Sin[u] Sin[v], Cos[v] + Log[Tan[v/2]] + u/5}", ["0", "4 Pi"], ["0.1", "1.9"], "", &[], "A pseudosphere that is twisted like a screw"),
    surface!("seashell", "sea shell|shell surface|snail shell", "{Exp[u/10] (1 + Cos[v]) Cos[u], Exp[u/10] (1 + Cos[v]) Sin[u], Exp[u/10] (Sin[v] - 3)}", ["-6 Pi", "2 Pi"], ["0", "2 Pi"], "", &[], "A circle that turns, moves and grows in the same proportion with every turn; many shells grow like that"),
];
fn find(t: &str) -> Option<&'static Surface> {
    let t = plain(t);
    SURFACES.iter().find(|c| plain(c.name) == t || c.also.split('|').any(|x| x == t))
}
fn of(e: &Expr) -> &'static Surface {
    e.as_str().and_then(find).unwrap_or(&SURFACES[0])
}
pub fn is(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| SURFACES.iter().any(|c| c.name == t))
}
pub fn read_name(t: &str) -> Option<Expr> {
    find(t).map(|c| s(c.name))
}
pub fn names(f: &mut dyn FnMut(&str)) {
    for c in SURFACES { f(c.name); f(&plain(c.name)); c.also.split('|').for_each(&mut *f) }
}
pub fn plot(cx: &mut Cx, a: &[Expr]) -> R {
    let c = of(&a[0]);
    cx.note(c.say);
    let range = |n: &str, r: &[&str; 2]| list(vec![Expr::sym(n), read(r[0]), read(r[1])]);
    done(call("ParametricPlot3D", vec![read(c.at), range("u", &c.u), range("v", &c.v), call("Rule", vec![Expr::sym("PlotLabel"), s(c.name)])]))
}
pub fn facts(cx: &mut Cx, a: &[Expr]) -> R {
    let c = of(&a[0]);
    cx.note(c.say);
    let mut v = vec![rule("surface", s(c.name)), rule("points", read(c.at))];
    if !c.eq.is_empty() { v.push(rule("equation", read(c.eq))) }
    v.extend(c.facts.iter().map(|(n, t)| rule(n, read(t))));
    done(cx.value(&list(v))?)
}
pub fn all(_: &mut Cx, _: &[Expr]) -> R {
    done(list(SURFACES.iter().map(|c| s(c.name)).collect()))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn formulas_can_be_read() {
        for c in SURFACES {
            for t in [c.at, c.u[0], c.u[1], c.v[0], c.v[1]].into_iter().chain((!c.eq.is_empty()).then_some(c.eq)).chain(c.facts.iter().map(|f| f.1)) { read(t); }
            assert_eq!(find(c.name).map(|x| x.name), Some(c.name));
        }
    }
}
