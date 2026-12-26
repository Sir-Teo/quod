//! Molecules from their SMILES text (chains, branches, rings and double bonds of the common elements). A molecule can stand
//! in for a graph, so everything known about graphs is known about molecules, though neither area names a function of the
//! other in code.
#![forbid(unsafe_code)]
use quod_area::{Area, Basis::Exact, Cx, Entry, No, Out, R};
use quod_expr::Expr;

pub const AREA: Area = Area::new("molecules", "Molecules", &[
    Entry::value("Molecule", "a molecule").read(typed).names(names).samples(&[("ethanol", "Molecule[\"CCO\"]"), ("benzene", "Molecule[\"C1=CC=CC=C1\"]"), ("caffeine", "Molecule[\"CN1C=NC2=C1C(=O)N(C(=O)N2C)C\"]")])
        .short(|e| {
            let s = e.args().first().and_then(|a| a.as_str()).unwrap_or("");
            KNOWN.iter().find(|k| k.1 == s).map_or(format!("the molecule {s}"), |k| format!("{} ({s})", k.0))
        })
        .becomes(&[("Graph", "BondGraph[#]")])
        .cards(&[("Formula", "MolecularFormula[#]"), ("Molar mass", "MolarMass[#]")]),
    Entry::run("Molecule[smiles: Text] -> Molecule", "the molecule with this SMILES text", Exact, molecule).cite("Weininger 1988, SMILES").examples(&[("Molecule[\"CCO\"]", "Molecule[\"CCO\"]"), ("Molecule[\"C(C\"]", "refused SMILES")]),
    Entry::run("MolecularFormula[m: Molecule] -> Text", "the atoms counted, carbon and hydrogen first", Exact, formula).cite("Hill 1900").ask(&["(formula|molecular formula|chemical formula) of {m}"])
        .examples(&[("formula of ethanol", "\"C2H6O\""), ("MolecularFormula[Molecule[\"CC(=O)O\"]]", "\"C2H4O2\"")]),
    // A sum of facts from another area: their sources arrive here by themselves.
    Entry::run("MolarMass[m: Molecule] -> Quantity", "the mass of one mole", Exact, mass).cite("sum over the atoms").ask(&["(molar mass|molecular weight) of {m}"])
        .laws(&["MolarMass[m] == MolarMass[Molecule[Part[m, 1]]]"]).examples(&[("molar mass of ethanol", "Quantity[46069/1000, \"g/mol\"]")]),
    Entry::run("BondGraph[m: Molecule] -> Graph", "atoms and the bonds between them, without hydrogen", Exact, bonds).cite("definition").laws(&["ConnectedQ[BondGraph[m]]"]).examples(&[("EdgeCount[BondGraph[Molecule[\"CCO\"]]]", "2"), ("diameter of benzene", "3")]),
]);
const KNOWN: &[(&str, &str)] = &[("water", "O"), ("ethanol", "CCO"), ("benzene", "C1=CC=CC=C1"), ("acetic acid", "CC(=O)O"), ("caffeine", "CN1C=NC2=C1C(=O)N(C(=O)N2C)C"), ("methane", "C")];

pub struct Atoms {
    pub symbols: Vec<&'static str>,
    pub bonds: Vec<(usize, usize, u8)>,
}
pub fn atoms(s: &str) -> Option<Atoms> {
    let mut a = Atoms { symbols: vec![], bonds: vec![] };
    let (mut last, mut back, mut order): (Option<usize>, Vec<usize>, u8) = (None, vec![], 1);
    let mut rings = [None; 10];
    for c in s.chars() {
        match c {
            '(' => back.push(last?),
            ')' => last = Some(back.pop()?),
            '=' => order = 2,
            '#' => order = 3,
            '0'..='9' => match rings[c as usize - 48].take() {
                Some(o) => a.bonds.push((o, last?, order)),
                None => rings[c as usize - 48] = last,
            },
            _ => {
                let n = ["C", "N", "O", "S", "P", "F"].iter().find(|x| x.starts_with(c))?;
                a.symbols.push(n);
                if let Some(l) = last {
                    a.bonds.push((l, a.symbols.len() - 1, order));
                }
                (last, order) = (Some(a.symbols.len() - 1), 1);
            }
        }
    }
    (back.is_empty() && rings.iter().all(Option::is_none) && !a.symbols.is_empty()).then_some(a)
}

/// For the index: a text without one of these is none of this kind.
fn names(f: &mut dyn FnMut(&str)) {
    KNOWN.iter().for_each(|k| f(k.0))
}
fn typed(t: &str) -> Option<Expr> {
    KNOWN.iter().find(|k| k.0.eq_ignore_ascii_case(t.trim())).map(|k| Expr::call("Molecule", vec![Expr::str(k.1)]))
}
type Counts = Vec<(&'static str, i64)>;
/// Atoms and bonds, and how many there are of each element with the hydrogen that SMILES leaves out.
fn count(s: &str) -> Option<(Atoms, Counts)> {
    let m = atoms(s)?;
    let mut free: Vec<i64> = m.symbols.iter().map(|s| match *s { "C" => 4, "N" | "P" => 3, "O" | "S" => 2, _ => 1 }).collect();
    for &(i, j, o) in &m.bonds {
        free[i] -= o as i64;
        free[j] -= o as i64;
    }
    if free.iter().any(|f| *f < 0) {
        return None;
    }
    let mut n: Counts = vec![("H", free.iter().sum())];
    for s in m.symbols.iter().copied() {
        match n.iter_mut().find(|x| x.0 == s) { Some(x) => x.1 += 1, None => n.push((s, 1)) }
    }
    n.sort_by_key(|x| match x.0 { "C" => (0, x.0), "H" => (1, x.0), _ => (2, x.0) });
    n.retain(|x| x.1 > 0);
    Some((m, n))
}
fn of(cx: &Cx, m: &Expr) -> R<(Atoms, Counts)> {
    let s = m.args().first().and_then(|s| s.as_str()).unwrap_or("");
    cx.spend(100 * s.len() as u64 + 100)?;
    count(s).map_or_else(|| cx.refuse(No::Input, "This is not a molecule in SMILES notation that can be read here"), Ok)
}
fn molecule(cx: &mut Cx, a: &[Expr]) -> R {
    of(cx, &Expr::call("Molecule", a.to_vec()))?;
    Ok(Out::Same)
}
fn formula(cx: &mut Cx, a: &[Expr]) -> R {
    let n = of(cx, &a[0])?.1;
    Ok(Out::Done(Expr::str(n.iter().map(|(s, k)| if *k == 1 { s.to_string() } else { format!("{s}{k}") }).collect::<String>())))
}
fn mass(cx: &mut Cx, a: &[Expr]) -> R {
    let n = of(cx, &a[0])?.1;
    let w = |s: &str| Expr::call("AtomicMass", vec![Expr::call("Entity", vec![Expr::str("ChemicalElement"), Expr::str(match s { "H" => "hydrogen", "C" => "carbon", "N" => "nitrogen", "O" => "oxygen", "S" => "sulfur", "P" => "phosphorus", _ => "fluorine" })])]);
    Ok(Out::Eval(Expr::call("Plus", n.into_iter().map(|(s, k)| Expr::call("Times", vec![k.into(), w(s)])).collect())))
}
fn bonds(cx: &mut Cx, a: &[Expr]) -> R {
    let m = of(cx, &a[0])?.0;
    let at = |k: usize| Expr::str(format!("{}{}", m.symbols[k], k + 1));
    let e = m.bonds.iter().map(|b| Expr::list(vec![at(b.0), at(b.1)])).collect();
    Ok(Out::Eval(Expr::call("Graph", vec![Expr::list((0..m.symbols.len()).map(at).collect()), Expr::list(e)])))
}
