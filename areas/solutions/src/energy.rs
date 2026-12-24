//! Heats of reaction from heats of formation.
use crate::amount::reaction;
use crate::balance::{find_arrow, split_side};
use crate::formula::{parse_formula, Formula};
use crate::names;
use crate::read::{formula, plain};
use crate::tool::*;
use quod_area::unit::quantity;
use quod_area::{say, Cx, No, R};
use quod_expr::{Expr, Source};
use std::sync::Arc;

/// Heat of formation at 25 °C, kJ/mol: formula, state, value. The first row of a formula is its usual state. NASA Glenn, Chemical
/// Equilibrium with Applications, file thermo.inp (github.com/nasa/cea, Apache-2.0, retrieved 2026-12-24).
#[rustfmt::skip]
const HEATS: &[(&str, char, f64)] = &[
    ("H2O", 'l', -285.83), ("H2O", 'g', -241.826), ("CO2", 'g', -393.51), ("CO", 'g', -110.535), ("CH4", 'g', -74.6), ("CH3OH", 'l', -238.91), ("CH3OH", 'g', -200.94), ("CS2", 'g', 116.7), ("C2H2", 'g', 228.2), ("C2H4", 'g', 52.5), ("C2H6", 'g', -83.852),
    ("C2H5OH", 'l', -277.51), ("C2H5OH", 'g', -234.95), ("C3H8", 'g', -104.68), ("C4H10", 'g', -125.79), ("C5H12", 'l', -173.49), ("C5H12", 'g', -146.76), ("C6H6", 'l', 49.08), ("C6H6", 'g', 82.88), ("C6H14", 'l', -198.66), ("C7H8", 'l', 12.18), ("C7H16", 'l', -224.35), ("C8H18", 'l', -250.26), ("C8H18", 'g', -208.75), ("CH2O", 'g', -108.58),
    ("HBr", 'g', -36.29), ("HCN", 'g', 133.082), ("HCl", 'g', -92.31), ("HF", 'g', -273.3), ("HI", 'g', 26.359), ("H2O2", 'l', -187.78), ("H2O2", 'g', -135.88), ("H2S", 'g', -20.6), ("H2SO4", 'l', -813.989), ("NH3", 'g', -45.94), ("NO", 'g', 91.271), ("NO2", 'g', 34.193), ("N2H4", 'l', 50.38), ("N2O", 'g', 81.6), ("N2O4", 'g', 11.111), ("O3", 'g', 141.8),
    ("SO2", 'g', -296.81), ("SO3", 'g', -395.9), ("HNO3", 'l', -173.013), ("NH4NO3", 's', -365.6), ("CaCO3", 's', -1206.6), ("CaCl2", 's', -795.8), ("CaO", 's', -634.92), ("Ca(OH)2", 's', -985.9), ("CuO", 's', -155.645), ("CuSO4", 's', -768.601), ("FeS", 's', -99.621), ("FeS2", 's', -171.544), ("Fe2O3", 's', -824.248), ("Fe3O4", 's', -1118.383),
    ("KCl", 's', -436.49), ("KNO3", 's', -494.0), ("KOH", 's', -423.4), ("K2CO3", 's', -1151.5), ("MgCl2", 's', -644.3), ("MgO", 's', -601.6), ("Mg(OH)2", 's', -924.35), ("NH4Cl", 's', -314.553), ("NaCl", 's', -411.26), ("NaNO3", 's', -467.7), ("NaOH", 's', -425.8), ("Na2CO3", 's', -1129.19), ("SiO2", 's', -910.7), ("ZnSO4", 's', -980.144),
];
/// Elements in the state that counts as 0.
const ELEMENTS: &[(&str, char)] = &[("H2", 'g'), ("O2", 'g'), ("N2", 'g'), ("Cl2", 'g'), ("F2", 'g'), ("Br2", 'l'), ("I2", 's'), ("C", 's'), ("S", 's'), ("S8", 's'), ("Fe", 's'), ("Cu", 's'), ("Mg", 's'), ("Al", 's'), ("Na", 's'), ("K", 's'), ("Ca", 's'), ("Zn", 's'), ("Si", 's'), ("Ag", 's'), ("Hg", 'l')];
fn source(cx: &mut Cx, claim: String) {
    let mut s = Source::new("NASA Glenn Research Center, Chemical Equilibrium with Applications, thermo.inp", claim);
    s.licence = "Apache-2.0".into();
    s.retrieved = "2026-12-24".into();
    cx.source(Arc::new(s));
}
fn heat(f: &Formula, state: Option<char>) -> Option<(f64, char)> {
    if let Some(e) = ELEMENTS.iter().find(|e| e.0 == f.text) {
        return state.is_none_or(|s| s == e.1).then_some((0.0, e.1));
    }
    let is = |t: &str| t == f.text || parse_formula(t).is_ok_and(|g| g.atoms == f.atoms && g.charge == f.charge);
    HEATS.iter().find(|h| is(h.0) && state.is_none_or(|s| s == h.1)).map(|h| (h.2, h.1))
}
fn kj(x: f64) -> Expr {
    quantity(Expr::rat(places(x, 1)), "kJ/mol")
}
fn state(c: char) -> &'static str {
    match c { 'g' => "gas", 'l' => "liquid", _ => "solid" }
}
pub fn formation(cx: &mut Cx, a: &[Expr]) -> R {
    let f = formula(cx, &a[0])?;
    let Some((h, s)) = heat(&f, None) else {
        return cx.refuse(No::Unsupported, say!("The heat of formation of {f} is not in this table", f = f.text));
    };
    if h == 0.0 { cx.note("An element in its usual form counts as 0"); }
    source(cx, format!("{} {}: {h} kJ/mol at 298.15 K", f.text, state(s)));
    cx.note(say!("As a {s}, at 25 °C and 1 bar", s = state(s)));
    done(kj(h))
}
/// "(g)" and the like behind the formulas of a written equation.
fn states(t: &str) -> Vec<(String, char)> {
    let Some((k, n)) = find_arrow(t) else { return vec![] };
    [&t[..k], &t[n..]].iter().flat_map(|s| split_side(s)).filter_map(|p| {
        let c = ["(g)", "(l)", "(s)", "(aq)"].iter().find(|e| p.trim().ends_with(**e))?;
        let f = names::compound(crate::balance::split_coefficient(&p).1.trim())?;
        Some((f.text, if *c == "(aq)" { 'a' } else { c.chars().nth(1)? }))
    }).collect()
}
fn total(cx: &mut Cx, t: &str, steam: bool) -> R<(crate::amount::Reaction, f64)> {
    let r = reaction(cx, t, &[], None)?;
    let typed = states(t);
    let mut sum = 0.0;
    let mut used = vec![];
    for (side, sign) in [(&r.left, -1.0), (&r.right, 1.0)] {
        for (f, n) in side {
            let want = typed.iter().find(|s| s.0 == f.text).map(|s| s.1).or((steam && f.text == "H2O").then_some('g'));
            if want == Some('a') { return cx.refuse(No::Unsupported, "Heats of formation of dissolved ions are not in this table yet"); }
            let Some((h, s)) = heat(f, want) else {
                return cx.refuse(No::Unsupported, say!("The heat of formation of {f} is not in this table", f = f.text.clone()));
            };
            cx.step("FormationStep", Expr::str(f.text.clone()), kj(h));
            used.push(format!("{} {}: {h}", f.text, state(s)));
            sum += sign * n * h;
        }
    }
    source(cx, format!("heats of formation at 298.15 K in kJ/mol: {}", used.join("; ")));
    Ok((r, sum))
}
pub fn reaction_heat(cx: &mut Cx, a: &[Expr]) -> R {
    let (r, h) = total(cx, text(&a[0]), false)?;
    cx.note(say!("For {r}, in the numbers of moles written there, at 25 °C and 1 bar: heats of formation on the right minus those on the left", r = r.text));
    cx.note(if h < 0.0 { "Below 0: the reaction gives off heat (exothermic)" } else { "Above 0: the reaction takes up heat (endothermic)" });
    done(kj(h))
}
pub fn combustion(cx: &mut Cx, a: &[Expr]) -> R {
    let f = formula(cx, &a[0])?;
    let (r, h) = total(cx, &format!("burning {}", f.text), text(&a[1]) == "gas")?;
    let one = r.left.iter().find(|x| x.0.text != "O2").map_or(1.0, |x| x.1);
    let m = molar(cx, &f)?;
    let (one_mole, gram) = (h / one, -h / one / m);
    cx.note(say!("For one mole in {r}, at 25 °C, with {w}. That is {g} kJ for each gram", r = r.text, w = if text(&a[1]) == "gas" { "the water as vapour" } else { "the water condensed to a liquid" }, g = plain(&figures(gram, 3))));
    done(kj(one_mole))
}
/// Heat of an amount that burns.
pub fn burned(cx: &mut Cx, a: &[Expr]) -> R {
    let (q, f) = (a[0].args()[0].clone(), formula(cx, &a[0].args()[1])?);
    if q.as_str().is_some() { return cx.refuse(No::Input, "Say how much burns, in grams or in moles"); }
    let m = molar(cx, &f)?;
    let n = if is(&q, "mol") { size(cx, &q, "mol")?.to_f64() } else { size(cx, &q, "g")?.to_f64() / m };
    let (r, h) = total(cx, &format!("burning {}", f.text), false)?;
    let one = r.left.iter().find(|x| x.0.text != "O2").map_or(1.0, |x| x.1);
    cx.note(say!("{r}, {n} mol, with the water condensed. When it leaves as vapour, about a tenth less for most fuels", r = r.text, n = plain(&figures(n, 4))));
    done(quant(-h / one * n, "kJ"))
}
