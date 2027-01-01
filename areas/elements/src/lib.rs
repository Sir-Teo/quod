//! The chemical elements. The columns of the file become functions, phrases, cards and help by themselves; the code only adds
//! the same properties by their names in one function, and which elements are liquid at a temperature.
#![forbid(unsafe_code)]
use quod_area::{say, unit, Area, Basis::Sourced, Cx, Entry, No, Out, R};
use quod_expr::Expr;

pub const AREA: Area = Area::new("elements", "Chemical elements", &[
    Entry::facts("ChemicalElement", "a chemical element|chemical elements", include_str!("elements.tsv")).examples(&[
        ("atomic number of iron", "26"),
        ("AtomicMass[Entity[\"ChemicalElement\", \"iron\"]]", "Quantity[55845/1000, \"g/mol\"]"),
        ("square root of the atomic number of iron", "Sqrt[26]"),
        ("atomic number of iron, copper and gold", "{26, 29, 79}"),
        ("chemical element with the largest density", "Entity[\"ChemicalElement\", \"osmium\"]"),
        ("boiling point of iron", "Quantity[313415/100, \"K\"]"),
        ("electronegativity of fluorine", "398/100"),
    ]),
    Entry::kind("MatterState", "solid, liquid or a gas", |e| matches!(e.as_str(), Some("solid" | "liquid" | "gas"))).read(read_state).samples(&[("liquid", "\"liquid\""), ("gaseous", "\"gas\"")]),
    Entry::run("ElementData[element: Any, property: Text] -> Any", "a property of a chemical element by its name: AtomicNumber, AtomicMass, Density, MeltingPoint, BoilingPoint, Electronegativity", Sourced, data).cite("The file of this area, each figure with its source")
        .examples(&[("ElementData[\"Copper\", \"AtomicNumber\"]", "29"), ("ElementData[\"Fe\", \"AtomicMass\"]", "Quantity[55845/1000, \"g/mol\"]"), ("ElementData[26, \"AtomicNumber\"]", "26"), ("ElementData[\"Copper\", \"MeltingPoint\"] == MeltingPoint[Entity[\"ChemicalElement\", \"copper\"]]", "True"), ("ElementData[\"Blurbium\", \"Density\"]", "refused no element"), ("ElementData[\"Iron\", \"Taste\"]", "refused Known are")]),
    Entry::run("ElementsInState[state: MatterState, temperature: Temperature = Quantity[25, \"degC\"]] -> List", "the elements that are solid, liquid or gases at a temperature", Sourced, in_state).cite("The melting and boiling points of this area at normal pressure")
        .ask(&["[(which|what|the|all|list of|list the|name the)] [chemical] elements [(that|which)] (are|is|) {state} at [(room temperature|standard temperature|normal temperature|25 °c|standard conditions)]", "[(which|what|all|list of|list the|name the)] [chemical] elements [(that|which)] (are|is|) {state} at {temperature}", "{state} [chemical] elements [at room temperature]", "(which|what) [chemical] elements are {state} [at room temperature]"])
        .examples(&[("elements that are liquid at room temperature", "{Entity[\"ChemicalElement\", \"bromine\"], Entity[\"ChemicalElement\", \"mercury\"]}"), ("ElementsInState[\"liquid\", Quantity[30, \"degC\"]]", "{Entity[\"ChemicalElement\", \"gallium\"], Entity[\"ChemicalElement\", \"bromine\"], Entity[\"ChemicalElement\", \"caesium\"], Entity[\"ChemicalElement\", \"mercury\"]}"), ("Length[ElementsInState[\"gas\"]]", "11"), ("ElementsInState[\"gas\", Quantity[3, \"m\"]]", "refused temperature"), ("which elements are liquid at 30 °c", "ElementsInState[\"liquid\", Quantity[30, \"degC\"]]")]),
]);
const PROPERTIES: [&str; 6] = ["AtomicNumber", "AtomicMass", "Density", "MeltingPoint", "BoilingPoint", "Electronegativity"];
fn rows() -> impl Iterator<Item = Vec<&'static str>> {
    include_str!("elements.tsv").lines().filter(|l| !l.starts_with('#') && !l.starts_with("key\t")).map(|l| l.split('\t').collect())
}
fn read_state(t: &str) -> Option<Expr> {
    Some(Expr::str(match t.trim() { "solid" | "solids" => "solid", "liquid" | "liquids" => "liquid", "gas" | "gases" | "gaseous" | "a gas" => "gas", _ => return None }))
}
fn entity(name: &str) -> Expr {
    Expr::call("Entity", vec![Expr::str("ChemicalElement"), Expr::str(name)])
}
fn data(cx: &mut Cx, a: &[Expr]) -> R {
    let low = a[0].as_str().map(str::to_lowercase).or_else(|| match a[0].args_of("Entity") { Some([k, n]) if k.as_str() == Some("ChemicalElement") => n.as_str().map(String::from), _ => None });
    let number = a[0].as_i64().map(|n| n.to_string());
    // A symbol of an element is written in its own way: Co is cobalt, and CO is none
    let is = |r: &Vec<&str>| low.as_deref().is_some_and(|l| l == r[0] || r.get(1).is_some_and(|s| !s.is_empty() && s.split(',').any(|s| s == l)) && a[0].as_str().is_none_or(|t| t[1..] == l[1..])) || number.as_deref().is_some_and(|n| r.get(2) == Some(&n));
    let Some(r) = rows().find(is) else { return cx.refuse(No::Input, say!("There is no element with the name or the number {e}", e = &a[0])) };
    let p = a[1].as_str().unwrap_or("");
    match PROPERTIES.iter().find(|x| x.eq_ignore_ascii_case(&p.replace(' ', ""))) {
        Some(f) => Ok(Out::Eval(Expr::call(*f, vec![entity(r[0])]))),
        None => cx.refuse(No::Unsupported, say!("The property {p} of elements is not known here. Known are {all}", p = p, all = PROPERTIES.join(", "))),
    }
}
fn in_state(cx: &mut Cx, a: &[Expr]) -> R {
    let Some([t, u]) = a[1].args_of("Quantity") else { return cx.refuse(No::Input, "This needs a temperature, such as Quantity[25, \"degC\"]") };
    let k = unit::unit(u.as_str().unwrap_or("")).filter(|k| unit::unit("K").is_some_and(|w| w.dim == k.dim));
    let Some(t) = k.and_then(|k| cx.value(&k.base(t.clone())).ok()).and_then(|t| t.as_rat()).map(|t| t.to_f64()) else { return cx.refuse(No::Input, "This needs a temperature, such as Quantity[25, \"degC\"]") };
    let (mut v, mut unknown) = (vec![], 0);
    for r in rows() {
        let at = |k: usize| r.get(k).and_then(|x| x.parse::<f64>().ok());
        let state = match (at(5), at(6)) {
            (Some(m), _) if t < m => "solid",
            (_, Some(b)) if t >= b => "gas",
            (Some(m), Some(b)) if m < b => "liquid",
            _ => { unknown += 1; continue }
        };
        if Some(state) == a[0].as_str() { v.push(entity(r[0])) }
    }
    if unknown > 0 {
        cx.note(say!("For {n} elements, most of them heavy ones of which only a few atoms were ever made, the state at this temperature is not known", n = unknown as i64));
    }
    Ok(Out::Done(Expr::list(v)))
}
