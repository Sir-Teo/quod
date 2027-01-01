//! Molecules from their SMILES text (chains, branches, rings and double bonds of the common elements). A molecule can stand
//! in for a graph, so everything known about graphs is known about molecules, though neither area names a function of the
//! other in code.
#![forbid(unsafe_code)]
use quod_area::{Area, Basis::Exact, Basis::Sourced, Cx, Entry, No, Out, R};
use quod_expr::Expr;
use smiles::Mol;
mod shape;
mod smiles;
const WIKIDATA: &str = "Wikidata, CC0 1.0, December 2026";

pub const AREA: Area = Area::new("molecules", "Molecules", &[
    Entry::value("Molecule", "a molecule").read(typed).names(names).samples(&[("ethanol", "Molecule[\"CCO\"]"), ("benzene", "Molecule[\"c1ccccc1\"]"), ("caffeine", "Molecule[\"Cn1c(=O)c2c(ncn2C)n(C)c1=O\"]")])
        .short(|e| {
            let s = text(e);
            name_of(s).map_or(format!("the molecule {s}"), |k| format!("{k} ({s})"))
        })
        .becomes(&[("Graph", "BondGraph[#]")])
        .cards(&[("Formula", "MolecularFormula[#]"), ("Molar mass", "MolarMass[#]"), ("Structure", "MoleculePlot[#]")]),
    Entry::run("Molecule[smiles: Text] -> Molecule", "the molecule with this SMILES text or this name", Exact, molecule).cite("Weininger 1988, SMILES").examples(&[("Molecule[\"CCO\"]", "Molecule[\"CCO\"]"), ("Molecule[\"caffeine\"]", "Molecule[\"Cn1c(=O)c2c(ncn2C)n(C)c1=O\"]"), ("Molecule[\"[NH4+]\"]", "Molecule[\"[NH4+]\"]"), ("Molecule[\"C(C\"]", "refused SMILES"), ("Molecule[\"c1cccc1\"]", "refused SMILES")]),
    Entry::run("MolecularFormula[m: Molecule] -> Text", "the atoms counted, carbon and hydrogen first", Exact, formula).cite("Hill 1900").ask(&["(formula|molecular formula|chemical formula) of {m}"])
        .examples(&[("formula of ethanol", "\"C2H6O\""), ("MolecularFormula[Molecule[\"CC(=O)O\"]]", "\"C2H4O2\""), ("MolecularFormula[Molecule[\"c1ccc2[nH]ccc2c1\"]]", "\"C8H7N\""), ("MolecularFormula[Molecule[\"[NH4+]\"]]", "\"H4N+\"")]),
    Entry::means("MoleculeSmiles[m: Molecule] -> Text", "the structure written in one line, as programs of chemistry exchange it", "Part[m, 1]").cite("Weininger 1988, SMILES").ask(&["(smiles|smiles text|smiles string|smiles code|smiles notation|simplified molecular input) (of|for) {m}", "{m} (smiles|smiles text|smiles string|smiles code|smiles notation)"])
        .laws(&["MolarMass[Molecule[MoleculeSmiles[m]]] == MolarMass[m]"]).examples(&[("smiles of ethanol", "\"CCO\""), ("benzene smiles", "\"c1ccccc1\"")]),
    // A sum of facts from another area: their sources arrive here by themselves.
    Entry::run("MolarMass[m: Molecule] -> Quantity", "the mass of one mole", Exact, mass).cite("sum over the atoms").ask(&["(molar mass|molecular weight) of {m}"])
        .laws(&["MolarMass[m] == MolarMass[Molecule[Part[m, 1]]]"]).examples(&[("molar mass of ethanol", "Quantity[46069/1000, \"g/mol\"]")]),
    Entry::run("BondGraph[m: Molecule] -> Graph", "atoms and the bonds between them, without hydrogen", Exact, bonds).cite("definition").laws(&["ConnectedQ[BondGraph[m]]"]).examples(&[("EdgeCount[BondGraph[Molecule[\"CCO\"]]]", "2"), ("diameter of benzene", "3")]),
    Entry::run("MoleculePlot[m: Molecule] -> Drawing", "the structure as chemists draw it: a corner is carbon, and its hydrogen is left out", Exact, plot).cite("the bonds of the SMILES text; IUPAC, Graphical representation standards for chemical structure diagrams (2008)")
        .ask(&["(draw|sketch) [(the|a)] [(structure of|molecule of|molecule|structural formula of|skeletal formula of)] {m} [molecule]", "(structure|structural formula|skeletal formula|chemical structure|molecular structure|structure diagram) of {m}", "{m} (structure|structural formula|skeletal formula|chemical structure|molecular structure)"])
        .examples(&[("draw aspirin", "MoleculePlot[Molecule[\"CC(=O)Oc1ccccc1C(=O)O\"]]"), ("structure of glucose", "MoleculePlot[Molecule[\"OC[C@H]1OC(O)[C@H](O)[C@@H](O)[C@@H]1O\"]]")]),
    Entry::run("MeltingPoint[m: Molecule] -> Quantity", "where a substance melts", Sourced, melts).cite(WIKIDATA).ask(&["melting (point|temperature) of {m}", "(where|when|at what temperature|at which temperature) does {m} melt"]).examples(&[("melting point of naphthalene", "Quantity[803/10, \"degC\"]"), ("MeltingPoint[Molecule[\"CCCCCCCCCCO\"]]", "refused No such temperature")]),
    Entry::run("BoilingPoint[m: Molecule] -> Quantity", "where a substance boils", Sourced, boils).cite(WIKIDATA).ask(&["boiling (point|temperature) of {m}", "(where|when|at what temperature|at which temperature) does {m} boil"]).examples(&[("BoilingPoint[Molecule[\"CC(C)=O\"]]", "Quantity[56, \"degC\"]"), ("BoilingPoint[Molecule[\"CC(=O)Oc1ccccc1C(=O)O\"]]", "refused No such temperature")]),
]);
/// Names, SMILES, and the temperatures of melting and boiling in degrees Celsius.
fn known() -> impl Iterator<Item = [&'static str; 4]> {
    include_str!("molecules.tsv").lines().filter(|l| !l.starts_with('#')).filter_map(|l| { let mut f = l.split('\t'); Some([f.next()?, f.next()?, f.next().unwrap_or(""), f.next().unwrap_or("")]) })
}
fn smiles_of(name: &str) -> Option<&'static str> {
    let t = name.trim();
    known().find(|k| k[0].split('|').any(|n| n.eq_ignore_ascii_case(t))).map(|k| k[1])
}
fn name_of(smiles: &str) -> Option<&'static str> {
    known().find(|k| k[1] == smiles).and_then(|k| k[0].split('|').next())
}
/// For the index: a text without one of these is none of this kind.
fn names(f: &mut dyn FnMut(&str)) {
    known().for_each(|k| k[0].split('|').for_each(&mut *f))
}
fn typed(t: &str) -> Option<Expr> {
    smiles_of(t).map(|s| Expr::call("Molecule", vec![Expr::str(s)]))
}
type Counts = Vec<(&'static str, i64)>;
/// How many atoms there are of each element, with the hydrogen that SMILES leaves out.
fn count(m: &Mol) -> Counts {
    let mut n: Counts = vec![("H", m.atoms.iter().map(|a| a.h).sum())];
    for s in m.atoms.iter().map(|a| a.symbol) {
        match n.iter_mut().find(|x| x.0 == s) { Some(x) => x.1 += 1, None => n.push((s, 1)) }
    }
    n.sort_by_key(|x| match x.0 { "C" => (0, x.0), "H" => (1, x.0), _ => (2, x.0) });
    n.retain(|x| x.1 > 0);
    n
}
fn text(m: &Expr) -> &str {
    m.args().first().and_then(|s| s.as_str()).unwrap_or("")
}
fn of(cx: &Cx, m: &Expr) -> R<Mol> {
    cx.spend(100 * text(m).len() as u64 + 100)?;
    smiles::read(text(m)).map_or_else(|| cx.refuse(No::Input, "This is not a molecule in SMILES notation that can be read here, and no name of one that is known here"), Ok)
}
fn molecule(cx: &mut Cx, a: &[Expr]) -> R {
    if let Some(s) = a[0].as_str().and_then(smiles_of) {
        return Ok(Out::Done(Expr::call("Molecule", vec![Expr::str(s)])));
    }
    of(cx, &Expr::call("Molecule", a.to_vec()))?;
    Ok(Out::Same)
}
fn formula(cx: &mut Cx, a: &[Expr]) -> R {
    let m = of(cx, &a[0])?;
    let charge: i64 = m.atoms.iter().map(|a| a.charge).sum();
    let end = match charge { 0 => String::new(), 1 => "+".into(), -1 => "-".into(), c => format!("{}{}", if c > 0 { '+' } else { '-' }, c.abs()) };
    Ok(Out::Done(Expr::str(count(&m).iter().map(|(s, k)| if *k == 1 { s.to_string() } else { format!("{s}{k}") }).collect::<String>() + &end)))
}
fn mass(cx: &mut Cx, a: &[Expr]) -> R {
    let n = count(&of(cx, &a[0])?);
    let w = |s: &str| Expr::call("AtomicMass", vec![Expr::call("Entity", vec![Expr::str("ChemicalElement"), Expr::str(smiles::ELEMENTS.iter().find(|e| e.0 == s).map_or("", |e| e.1))])]);
    Ok(Out::Eval(Expr::call("Plus", n.into_iter().map(|(s, k)| Expr::call("Times", vec![k.into(), w(s)])).collect())))
}
fn bonds(cx: &mut Cx, a: &[Expr]) -> R {
    let m = of(cx, &a[0])?;
    let at = |k: usize| Expr::str(format!("{}{}", m.atoms[k].symbol, k + 1));
    let e = m.bonds.iter().map(|b| Expr::list(vec![at(b.0), at(b.1)])).collect();
    Ok(Out::Eval(Expr::call("Graph", vec![Expr::list((0..m.atoms.len()).map(at).collect()), Expr::list(e)])))
}
fn plot(cx: &mut Cx, a: &[Expr]) -> R {
    let m = of(cx, &a[0])?;
    cx.spend(3000 * m.atoms.len() as u64)?;
    let Some((at, close)) = shape::places(&m) else { return cx.refuse(No::Unsupported, "The rings of this molecule go through each other in a way that is not drawn flat here") };
    if m.stereo {
        cx.note("The drawing shows which atoms are bonded. It does not show which of them stand in front or behind, or on which side of a double bond");
    }
    if close < 0.4 {
        cx.note("Some atoms stand very close to each other in this flat drawing, though they are not bonded");
    }
    if shape::crossing(&m, &at) {
        cx.note("Where two lines cross without a corner, the bonds pass over each other: the molecule is not flat");
    }
    let name = name_of(text(&a[0])).unwrap_or("this molecule");
    Ok(Out::Done(shape::picture(&m, name, &at)))
}
fn temperature(cx: &mut Cx, a: &[Expr], column: usize) -> R {
    let t = known().find(|k| k[1] == text(&a[0])).and_then(|k| quod_num::Rat::parse(k[column]));
    let Some(t) = t else { return cx.refuse(No::Unsupported, "No such temperature is known here: many substances break up before, and for some the sources differ") };
    if column == 3 {
        cx.note("At normal pressure, 1013 hPa");
    }
    Ok(Out::Done(Expr::call("Quantity", vec![Expr::rat(t), Expr::str("degC")])))
}
fn melts(cx: &mut Cx, a: &[Expr]) -> R {
    temperature(cx, a, 2)
}
fn boils(cx: &mut Cx, a: &[Expr]) -> R {
    temperature(cx, a, 3)
}
#[cfg(test)]
mod test {
    use super::*;
    #[test]
    fn every_molecule_of_the_file_is_read_and_drawn() {
        for k in known() {
            let m = smiles::read(k[1]).unwrap_or_else(|| panic!("{}", k[0]));
            let (at, close) = shape::places(&m).unwrap_or_else(|| panic!("no drawing of {}", k[0]));
            assert!(close > 0.45, "{}: {close}", k[0]);
            for b in &m.bonds {
                let l = (at[b.0][0] - at[b.1][0]).hypot(at[b.0][1] - at[b.1][1]);
                assert!((0.45..1.6).contains(&l), "{}: a bond of length {l}", k[0]);
            }
        }
    }
}
