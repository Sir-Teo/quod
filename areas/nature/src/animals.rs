//! Animals, plants and fungi by name: what they are, what they weigh, how old they get. The weights, ages and times come from
//! two databases (tools/animals.py), the names of everything else from GBIF (tools/others.py).
use crate::genes::{done, rule};
use quod_area::unit::{number, quantity};
use quod_area::{fold, pack, say, Cx, No, Pack, R};
use quod_expr::Expr;
use std::collections::HashMap;
use std::sync::OnceLock;

pub struct Living {
    names: &'static str,
    pub latin: &'static str,
    kingdom: &'static str,
    phylum: &'static str,
    class: &'static str,
    order: &'static str,
    family: &'static str,
    /// Weight in g, greatest age in years, days carried, days in the egg, young at once: texts, empty where nobody knows
    figures: [&'static str; 5],
}
impl Living {
    pub fn name(&self) -> &'static str {
        self.names.split(',').next().unwrap_or("")
    }
    fn number(&self, k: usize) -> Option<f64> {
        self.figures[k].parse().ok()
    }
    fn is_tree(&self) -> bool {
        TREES.contains(&self.latin.split(' ').next().unwrap_or(""))
    }
    /// The class in English, with the group that people know where the class has none.
    fn kind(&self) -> &'static str {
        match self.class {
            "Mammalia" => "mammal", "Aves" => "bird", "Reptilia" => "reptile", "Amphibia" => "amphibian", "Insecta" => "insect", "Arachnida" => "arachnid", "Malacostraca" => "crustacean", "Cephalopoda" | "Gastropoda" | "Bivalvia" => "mollusc", "Clitellata" => "worm", "Asteroidea" => "echinoderm", "Scyphozoa" => "jellyfish",
            "Magnoliopsida" if self.is_tree() => "broadleaved tree", "Pinopsida" => "conifer",
            _ if self.phylum == "Chordata" => "fish", _ if self.kingdom == "Fungi" => "fungus", _ => "plant",
        }
    }
}
const TREES: &[&str] = &["Quercus", "Fagus", "Betula", "Acer", "Fraxinus", "Tilia", "Castanea", "Juglans", "Prunus", "Ulmus", "Alnus", "Populus", "Aesculus", "Robinia", "Malus", "Tectona", "Swietenia", "Ochroma", "Eucalyptus", "Olea"];

/// The page fetches them when a question may name a living thing.
static ANIMALS: Pack = pack!("animals.txt");
static OTHERS: Pack = pack!("others.txt");
fn all() -> &'static [Living] {
    static ALL: OnceLock<Vec<Living>> = OnceLock::new();
    ALL.get_or_init(|| {
        let beasts = ANIMALS.text().lines().filter_map(|l| {
            let p: Vec<&str> = l.split('|').collect();
            Some(Living { names: p[0], latin: p[1], kingdom: "Animalia", phylum: "Chordata", class: p[2], order: p[3], family: p[4], figures: p.get(5..10)?.try_into().ok()? })
        });
        let others = OTHERS.text().lines().filter_map(|l| {
            let p: Vec<&str> = l.split('|').collect();
            Some(Living { names: p[0], latin: p[1], kingdom: p[2], phylum: p[3], class: p[4], order: p[5], family: p.get(6)?, figures: [""; 5] })
        });
        beasts.chain(others).collect()
    })
}
/// Words for many animals at once. What they are can be said for all of them, what they weigh cannot.
const WIDE: &[(&str, &str)] = &[
    ("whale", "Balaenoptera musculus"), ("snake", "Vipera berus"), ("monkey", "Macaca mulatta"), ("bird", "Passer domesticus"), ("songbird", "Turdus merula"), ("lizard", "Lacerta agilis"), ("turtle", "Chelonia mydas"), ("tortoise", "Testudo hermanni"), ("shark", "Carcharodon carcharias"), ("insect", "Apis mellifera"), ("fish", "Salmo salar"),
    ("penguin", "Aptenodytes forsteri"), ("parrot", "Psittacus erithacus"), ("spider", "Araneus diadematus"), ("ape", "Pan troglodytes"), ("worm", "Lumbricus terrestris"), ("mammal", "Canis lupus"), ("reptile", "Lacerta agilis"), ("butterfly", "Danaus plexippus"), ("mosquito", "Aedes aegypti"),
];
fn singular(w: &str) -> String {
    match w {
        "mice" => return "mouse".into(), "geese" => return "goose".into(), "oxen" => return "cattle".into(), "octopi" => return "octopus".into(), "cows" => return "cow".into(), "men" | "people" => return "human".into(), "puppies" => return "dog".into(), "kittens" => return "cat".into(), "wolves" => return "wolf".into(), "calves" => return "cow".into(),
        _ => {}
    }
    if let Some(s) = w.strip_suffix("ies") { return format!("{s}y") }
    for end in ["ses", "xes", "ches", "shes", "oes"] {
        if w.ends_with(end) { return w[..w.len() - 2].into() }
    }
    if w.ends_with("ss") || w.ends_with("us") || w.ends_with("is") { w.into() } else { w.strip_suffix('s').unwrap_or(w).into() }
}
fn index() -> &'static HashMap<String, usize> {
    static KEYS: OnceLock<HashMap<String, usize>> = OnceLock::new();
    KEYS.get_or_init(|| {
        let mut m = HashMap::new();
        for (i, l) in all().iter().enumerate() {
            for n in l.names.split(',').chain([l.latin]) { m.entry(fold(n)).or_insert(i); }
        }
        m
    })
}
/// The name as it is shown, and the line it stands in.
fn lookup(t: &str) -> Option<(&'static str, &'static Living)> {
    let t = fold(t.trim().trim_end_matches('?').trim());
    let t = ["a ", "an ", "the "].iter().find_map(|a| t.strip_prefix(a)).unwrap_or(&t);
    let t = [" plant", " plants"].iter().find_map(|w| t.strip_suffix(w)).unwrap_or(t).to_string();
    let last = t.rfind(' ').map_or(0, |k| k + 1);
    let one = format!("{}{}", &t[..last], singular(&t[last..]));
    for t in [&t, &one] {
        if let Some(w) = WIDE.iter().find(|w| w.0 == *t) {
            return index().get(&fold(w.1)).map(|i| (w.0, &all()[*i]));
        }
        if let Some(l) = index().get(t).map(|i| &all()[*i]) {
            return Some((l.name(), l));
        }
    }
    None
}
pub fn read(t: &str) -> Option<Expr> {
    lookup(t).map(|l| Expr::str(l.0)).or_else(|| breed(t).map(|b| Expr::str(b.0)))
}
/// A name as text, or a thing that was typed by itself.
fn text(e: &Expr) -> Option<&str> {
    match e.args_of("LivingItem") { Some([t]) => t.as_str(), _ => e.as_str() }
}
pub fn is_name(e: &Expr) -> bool {
    text(e).is_some_and(|t| !t.trim().is_empty())
}
/// For the index: a text without one of these is none of this kind.
pub fn names(f: &mut dyn FnMut(&str)) {
    all().iter().for_each(|l| l.names.split(',').chain([l.latin]).for_each(&mut *f));
    BREEDS.iter().for_each(|b| b.1.split(',').chain([b.0]).for_each(&mut *f));
    ["mice", "geese", "oxen", "octopi", "men", "people", "puppies", "kittens", "calves"].into_iter().chain(WIDE.iter().map(|w| w.0)).for_each(&mut *f);
    crate::facts::past_names(f)
}
/// An animal typed by itself. Words that mean something else first, on a plate, in a sum or on a map, are left to others.
pub fn read_item(t: &str) -> Option<Expr> {
    const OTHER: &[&str] = &["mole", "swift", "crane", "seal", "boxer", "fly", "tick", "monarch", "ass", "human", "man", "kestrel", "bull", "bear", "buzzard", "cricket", "pike", "turkey", "jaguar", "puma", "python", "bug", "fish", "bird", "ray", "manta", "peregrine", "osprey", "cardinal", "caracal", "bat", "ferret", "robin", "polecat", "swallow", "leech", "worm"];
    let v = read(t).or_else(|| crate::facts::prehistoric(t))?;
    let name = v.as_str()?;
    let eaten = matches!(lookup(name), Some((_, l)) if l.kingdom != "Animalia" || EATEN.contains(&l.latin));
    let typed = fold(t.trim().trim_end_matches('?').trim());
    let typed = ["a ", "an ", "the "].iter().find_map(|a| typed.strip_prefix(a)).unwrap_or(&typed);
    (!eaten && !OTHER.contains(&typed) && !OTHER.contains(&singular(typed).as_str())).then(|| Expr::call("LivingItem", vec![v]))
}
const EATEN: &[&str] = &["Gallus gallus", "Meleagris gallopavo", "Anas platyrhynchos", "Anser anser", "Bos taurus", "Sus scrofa", "Ovis aries", "Capra hircus", "Salmo salar", "Salmo trutta", "Gadus morhua", "Thunnus thynnus", "Clupea harengus", "Cyprinus carpio", "Anguilla anguilla", "Homarus gammarus", "Homarus americanus", "Cancer pagurus", "Astacus astacus", "Mytilus edulis", "Octopus vulgaris", "Architeuthis dux", "Sepia officinalis", "Helix pomatia"];
pub fn is_item(e: &Expr) -> bool {
    matches!(e.args_of("LivingItem"), Some([t]) if t.as_str().is_some())
}
/// `lion, a mammal`: what it is stands beside the name, and with animals of the past when they lived.
pub fn said_item(e: &Expr) -> String {
    let t = text(e).unwrap_or("");
    if let Some(epoch) = lookup(t).is_none().then(|| crate::facts::epoch(t)).flatten() {
        return format!("{t}, an animal of the {epoch}");
    }
    let what = lookup(t).map(|l| l.1.kind()).or(breed(t).map(|_| "breed of dog")).unwrap_or("animal of the past");
    format!("{t}, {} {what}", if what.starts_with(['a', 'e', 'i', 'o', 'u']) { "an" } else { "a" })
}
fn find(cx: &Cx, e: &Expr) -> R<(&'static str, &'static Living)> {
    match text(e).and_then(lookup) {
        Some(l) => Ok(l),
        None if text(e).and_then(breed).is_some() => cx.refuse(No::Input, "This is a breed of dog, and the table has only its life expectancy"),
        None => cx.refuse(No::Input, say!("There is nothing about {what} here. The table has a few hundred well-known animals and plants", what = Expr::str(text(e).unwrap_or("")))),
    }
}
/// One species, and a sentence that says which one was taken.
fn species(cx: &mut Cx, e: &Expr) -> R<&'static Living> {
    let (name, l) = find(cx, e)?;
    if WIDE.iter().any(|w| w.0 == name) {
        return cx.refuse(No::Input, say!("There are many kinds of {name}, and they differ. Name one of them, such as {one}", name, one = l.name()));
    }
    cx.note(say!("Taken for the species {latin}, the {name}", latin = l.latin, name = l.name()));
    Ok(l)
}
fn digits(v: f64, n: usize) -> Expr {
    number(&format!("{:.*e}", n - 1, v)).map_or(Expr::real(v), Expr::rat)
}
fn weight(g: f64) -> Expr {
    if g >= 1e6 { quantity(digits(g / 1e6, 3), "t") } else if g >= 1e3 { quantity(digits(g / 1e3, 3), "kg") } else { quantity(digits(g, 3), "g") }
}
fn years(v: f64) -> Expr {
    quantity(digits(v, if v < 10.0 { 2 } else { 3 }), "yr")
}

// ---------- weight, age, young ----------

fn masses(l: &Living) -> Option<(f64, f64)> {
    let mut p = l.figures[0].split('-').map(|x| x.parse().ok());
    let a = p.next()??;
    Some((a, p.next().flatten().unwrap_or(a)))
}
pub fn mass(cx: &mut Cx, a: &[Expr]) -> R {
    let l = species(cx, &a[0])?;
    let Some((x, y)) = masses(l) else { return cx.refuse(No::Input, say!("The table has no single weight for the {name}: breeds and sexes differ too much, or the sources do", name = l.name())) };
    cx.note("The mean of grown animals in the databases. Single animals, and males and females, can be far from it");
    done(if x == y { weight(x) } else {
        cx.note("Two databases give two means, because they counted other sexes or places");
        Expr::list(vec![rule("from", weight(x)), rule("to", weight(y))])
    })
}
/// Typical ages from people who study the animals, in years: from and to, 0 for an open end.
const TYPICAL: &[(&str, f64, f64, &str)] = &[
    ("Balaenoptera musculus", 80.0, 90.0, NOAA), ("Megaptera novaeangliae", 80.0, 90.0, NOAA), ("Balaena mysticetus", 200.0, 0.0, NOAA), ("Monodon monoceros", 25.0, 50.0, NOAA), ("Tursiops truncatus", 40.0, 60.0, NOAA), ("Phoca vitulina", 25.0, 30.0, NOAA), ("Chelonia mydas", 70.0, 0.0, NOAA), ("Caretta caretta", 80.0, 0.0, NOAA), ("Carcharodon carcharias", 70.0, 0.0, NOAA),
    ("Felis catus", 14.0, 14.0, "Half of 4009 cats in England died before 14.0 years, half later (O'Neill and others, 2015)"),
    ("Canis lupus familiaris", 11.2, 11.2, TENG),
];
const NOAA: &str = "The typical age is from NOAA Fisheries";
const TENG: &str = "Life expectancy at birth of pet dogs in the United Kingdom (Teng and others, Scientific Reports 2022, CC BY 4.0). Small breeds live longer than large ones as a rule";
/// Life expectancy at birth in years, from the same work.
const BREEDS: &[(&str, &str, f64)] = &[
    ("jack russell terrier", "jack russell", 12.72), ("yorkshire terrier", "yorkie", 12.54), ("border collie", "", 12.10), ("springer spaniel", "english springer spaniel", 11.92), ("labrador retriever", "labrador", 11.77), ("staffordshire bull terrier", "staffie", 11.33), ("cocker spaniel", "", 11.31), ("shih-tzu", "shih tzu", 11.05),
    ("cavalier king charles spaniel", "king charles spaniel", 10.45), ("german shepherd", "german shepherd dog,alsatian", 10.16), ("boxer", "", 10.04), ("beagle", "", 9.85), ("siberian husky", "husky", 9.53), ("chihuahua", "", 7.91), ("american bulldog", "", 7.79), ("pug", "", 7.65), ("english bulldog", "bulldog", 7.39), ("french bulldog", "frenchie", 4.53),
];
fn breed(t: &str) -> Option<&'static (&'static str, &'static str, f64)> {
    let t = fold(t.trim().trim_end_matches('?').trim());
    let t = ["a ", "an ", "the "].iter().find_map(|a| t.strip_prefix(a)).unwrap_or(&t).trim_end_matches(" dogs").trim_end_matches(" dog");
    BREEDS.iter().find(|b| [t, t.strip_suffix('s').unwrap_or(t)].iter().any(|t| b.0 == *t || b.1.split(',').any(|n| n == *t && !n.is_empty())))
}
fn typical(l: &Living) -> Option<&'static (&'static str, f64, f64, &'static str)> {
    TYPICAL.iter().find(|t| t.0 == l.latin)
}
pub fn life_span(cx: &mut Cx, a: &[Expr]) -> R {
    if let Some(b) = text(&a[0]).filter(|t| lookup(t).is_none()).and_then(breed) {
        cx.note(TENG);
        if b.2 < 9.0 { cx.note("Young dogs weigh heavily in this figure: a breed that has become popular lately looks shorter-lived than it is") }
        return done(Expr::list(vec![rule("life expectancy at birth", years(b.2))]));
    }
    let l = species(cx, &a[0])?;
    let mut v = vec![];
    if let Some((_, from, to, why)) = typical(l) {
        if from == to { v.push(rule("typical", years(*from))) } else { v.push(rule(if *to == 0.0 { "typical, more than" } else { "typical, from" }, years(*from))) }
        if to > from { v.push(rule("typical, to", years(*to))) }
        cx.note(*why);
    }
    if let Some(r) = l.number(1) {
        v.push(rule("record", years(r)));
        cx.note("The record is the greatest age in databases of 2009 and 2015, often in a zoo. An older animal may have been found since");
        if v.len() == 1 { cx.note("No typical age is known here. Most animals die much younger than the record, many of them in their first year") }
    }
    if v.is_empty() {
        return cx.refuse(No::Input, say!("The table has no age for the {name} that can be trusted", name = l.name()));
    }
    done(Expr::list(v))
}
/// Days, or months of 30.4 days where people count in months.
fn carried(l: &Living) -> Option<(f64, &'static str)> {
    match l.latin {
        "Canis lupus familiaris" => Some((62.7, "The mean for kangal dogs (Bektasoglu and Kirmizibayrak 2025, CC BY 4.0); 58 to 68 days are normal, counted from the mating")),
        "Ovis aries" => Some((147.0, "The mean of matings that were seen (Yilmaz and Tekin 2026, CC BY 4.0)")),
        _ => l.number(2).map(|d| (d, "")),
    }
}
pub fn gestation(cx: &mut Cx, a: &[Expr]) -> R {
    let l = species(cx, &a[0])?;
    if l.kingdom == "Animalia" && l.class != "Mammalia" {
        return cx.refuse(No::Input, say!("The {name} does not carry its young like a mammal. Ask how long its eggs take to hatch", name = l.name()));
    }
    let Some((d, why)) = carried(l) else { return cx.refuse(No::Input, say!("The table has no time for the {name} that can be trusted. In some animals the egg rests for months before it grows, and sources count that in different ways", name = l.name())) };
    if !why.is_empty() { cx.note(why) } else { cx.note("The mean of the databases; a few per cent more or less are normal") }
    done(if d < 100.0 { quantity(digits(d, 3), "d") } else {
        Expr::list(vec![rule("days", quantity(digits(d, 3), "d")), rule("months", digits(d / 30.4375, 3))])
    })
}
pub fn hatching(cx: &mut Cx, a: &[Expr]) -> R {
    let l = species(cx, &a[0])?;
    let d = if l.latin == "Gallus gallus" { Some(21.0) } else { l.number(3) };
    let Some(d) = d else { return cx.refuse(No::Input, if l.class == "Mammalia" { say!("The {name} is a mammal and has no eggs to hatch. Ask for its gestation", name = l.name()) } else { say!("The table has no time for the eggs of the {name}", name = l.name()) }) };
    if l.class == "Reptilia" { cx.note("Eggs of reptiles take shorter or longer with the warmth of the ground") }
    done(quantity(digits(d, 3), "d"))
}
pub fn young(cx: &mut Cx, a: &[Expr]) -> R {
    let l = species(cx, &a[0])?;
    // Six is the clutch of a bird that broods, and nobody who asks about a hen means that
    if l.latin == "Gallus gallus" {
        return cx.refuse(No::Unsupported, "A hen whose eggs are taken away goes on laying for months, and how many eggs that makes depends on the breed. The table here has only the clutch of wild birds, about 6 eggs");
    }
    let Some(n) = l.number(4) else { return cx.refuse(No::Input, say!("The table does not say how many young the {name} has", name = l.name())) };
    cx.note(if l.class == "Mammalia" { "Young in one litter, on average" } else { "Eggs in one clutch, on average" });
    done(digits(n, 2))
}
pub fn compare(cx: &mut Cx, a: &[Expr]) -> R {
    let (x, y) = (species(cx, &a[0])?, species(cx, &a[1])?);
    let (Some(m), Some(n)) = (masses(x), masses(y)) else { return cx.refuse(No::Input, "The table does not have a weight for both") };
    if x.latin == y.latin || m.0 <= n.1 && n.0 <= m.1 {
        return cx.refuse(No::Unsupported, "Their weights overlap, so neither is heavier as a rule");
    }
    let ((big, w), (small, v)) = if m.0 > n.1 { ((x, m), (y, n)) } else { ((y, n), (x, m)) };
    cx.note(say!("{big}: {w}. {small}: {v}. About {k} times as much", big = big.name(), w = weight(w.0), small = small.name(), v = weight(v.1), k = digits((w.0 + w.1) / (v.0 + v.1), 2)));
    done(Expr::str(big.name()))
}

// ---------- speed and records ----------

/// km/h, and how it was measured.
const SPEEDS: &[(&str, f64, &str)] = &[
    ("Falco peregrinus", 320.0, "In a dive at prey; more than 320 km/h (200 mph) says the U.S. National Park Service. In level flight it is far slower"),
    ("Acinonyx jubatus", 104.0, "Measured over 200 m with a tame cheetah (Sharp 1997). Wild ones with a collar reached 93 km/h (Wilson and others 2013), and mostly run at half of that"),
    ("Antilocapra americana", 89.0, "55 mph, by the U.S. National Park Service. It keeps up a high speed far longer than a cheetah"),
    ("Struthio camelus", 69.0, "43 mph, by the Smithsonian National Zoo. The fastest bird on foot"),
    ("Bison bison", 55.0, "35 mph, by the U.S. National Park Service"), ("Canis lupus", 56.0, "35 mph over a short way, by the U.S. National Park Service"), ("Ursus arctos", 56.0, "35 mph over a short way, by the U.S. National Park Service. Nobody can outrun a bear"), ("Ursus americanus", 56.0, "35 mph over a short way, by the U.S. Forest Service; others say 40 to 48 km/h"),
    ("Isurus oxyrinchus", 70.0, "In a burst, by NOAA Fisheries. The fastest shark"), ("Elephas maximus", 24.5, "Measured at 6.8 m/s (Hutchinson and others 2003)"), ("Homo sapiens", 44.0, "The fastest stretch of the best sprinter, 12.3 m/s (Berlin 2009). Most people reach 20 to 25 km/h"),
];
pub fn speed(cx: &mut Cx, a: &[Expr]) -> R {
    let l = species(cx, &a[0])?;
    let Some((_, v, how)) = SPEEDS.iter().find(|s| s.0 == l.latin) else { return cx.refuse(No::Input, say!("The table has no measured speed for the {name}. For most animals only guesses are passed on. It has the peregrine falcon, the cheetah, the pronghorn, the ostrich and a few others", name = l.name())) };
    cx.note(*how);
    cx.note(say!("In other units {a} or {b}", a = quantity(digits(v / 1.609344, 2), "mph"), b = quantity(digits(v / 3.6, 2), "m/s")));
    done(quantity(digits(*v, 3), "km/h"))
}
/// (what is asked, among whom, who it is, what to say)
type Best = (&'static str, &'static str, &'static str, &'static str);
const RECORDS: &[Best] = &[
    ("fastest", "animal,bird", "peregrine falcon", "More than 320 km/h (200 mph) in a dive, by the U.S. National Park Service. On land it is the cheetah with about 100 km/h"),
    ("fastest", "land animal,mammal,land mammal", "cheetah", "104 km/h were measured with a tame one, 93 km/h with wild ones (Sharp 1997, Wilson and others 2013). In the air some bats may be faster, which is disputed"),
    ("fastest", "shark", "shortfin mako", "About 70 km/h in a burst, by NOAA Fisheries"),
    ("largest", "animal,mammal,whale", "blue whale", "Up to 150 t and 33 m by NOAA Fisheries, more than any other animal that is known for certain"),
    ("largest", "land animal,land mammal", "african elephant", "4.5 t on average in the database, and single bulls much more"),
    ("largest", "bird", "common ostrich", "109 kg on average in the database"),
    ("largest", "reptile", "saltwater crocodile", "200 kg on average in the database, and old males several times as much"),
    ("smallest", "bird", "bee hummingbird", "1.9 g on average in the database"),
    ("smallest", "mammal,land mammal", "etruscan shrew", "2.3 g on average in the database. Measured by the length of its skull the bumblebee bat is as small"),
    ("oldest", "mammal,whale", "bowhead whale", "More than 200 years, by NOAA Fisheries"),
];
/// Among whom: the word that is kept, and other words for it.
const AMONG: &[(&str, &str)] = &[("animal", "animals,creature,creatures,animal ever,animal of all time"), ("land animal", "land animals,animal on land,animal on foot"), ("mammal", "mammals"), ("land mammal", "land mammals"), ("bird", "birds"), ("reptile", "reptiles"), ("shark", "sharks"), ("whale", "whales"), ("fish", "fishes"), ("insect", "insects"), ("snake", "snakes"), ("dinosaur", "dinosaurs")];
/// `land animal`, `birds in the world`.
pub fn among(t: &str) -> Option<Expr> {
    let t = fold(t.trim().trim_end_matches('?').trim());
    let t = [" in the world", " on earth", " on the planet", " alive", " in the sea", " of all"].iter().find_map(|w| t.strip_suffix(w)).unwrap_or(&t);
    AMONG.iter().find(|a| a.0 == t || a.1.split(',').any(|w| w == t)).map(|a| Expr::str(a.0))
}
pub fn is_among(e: &Expr) -> bool {
    e.as_str().and_then(among).is_some_and(|r| r == *e)
}
pub fn record(cx: &mut Cx, a: &[Expr]) -> R {
    let (best, who) = (a[0].as_str().unwrap_or(""), a[1].as_str().unwrap_or(""));
    let Some(r) = RECORDS.iter().find(|r| r.0 == best && r.1.split(',').any(|w| w == who)) else { return cx.refuse(No::Input, "This record is not in the table here: either nobody has measured it well, or the sources disagree") };
    cx.note(r.3);
    done(Expr::str(r.2))
}

// ---------- what something is ----------

pub fn taxonomy(cx: &mut Cx, a: &[Expr]) -> R {
    let l = species(cx, &a[0])?;
    let ranks = [("kingdom", l.kingdom), ("phylum", l.phylum), ("class", l.class), ("order", l.order), ("family", l.family), ("genus", l.latin.split(' ').next().unwrap_or("")), ("species", l.latin)];
    cx.note(if l.figures.iter().all(|f| f.is_empty()) { "By the GBIF backbone taxonomy, read in December 2026" } else { "By the Amniote Life History Database of 2015. Authors draw some orders and families differently" });
    done(Expr::list(ranks.iter().filter(|r| !r.1.is_empty()).map(|r| rule(r.0, Expr::str(r.1))).collect()))
}
pub fn latin(cx: &mut Cx, a: &[Expr]) -> R {
    let l = species(cx, &a[0])?;
    done(Expr::str(l.latin))
}
/// Groups that people ask for: their names, and who belongs to them.
type Group = (&'static str, fn(&Living) -> bool);
const APES: &[&str] = &["Hominidae", "Hylobatidae"];
const SNAKES: &[&str] = &["Boidae", "Pythonidae", "Elapidae", "Viperidae", "Colubridae"];
const GROUPS: &[Group] = &[
    ("mammal", |l| l.class == "Mammalia"), ("bird", |l| l.class == "Aves"), ("reptile", |l| l.class == "Reptilia"), ("amphibian", |l| l.class == "Amphibia"), ("fish", |l| l.phylum == "Chordata" && l.kind() == "fish"), ("insect", |l| l.class == "Insecta"),
    ("arachnid", |l| l.class == "Arachnida"), ("spider", |l| l.order == "Araneae"), ("crustacean", |l| l.class == "Malacostraca"), ("mollusc,mollusk", |l| l.phylum == "Mollusca"), ("vertebrate", |l| l.phylum == "Chordata"), ("invertebrate", |l| l.kingdom == "Animalia" && l.phylum != "Chordata"),
    ("animal", |l| l.kingdom == "Animalia"), ("plant", |l| l.kingdom == "Plantae"), ("fungus", |l| l.kingdom == "Fungi"), ("rodent", |l| l.order == "Rodentia"), ("primate", |l| l.order == "Primates"), ("marsupial", |l| ["Diprotodontia", "Dasyuromorphia", "Didelphimorphia"].contains(&l.order)), ("monotreme", |l| l.order == "Monotremata"),
    ("cetacean", |l| l.order.starts_with("Cetacea")), ("feline,member of the cat family", |l| l.family == "Felidae"), ("big cat", |l| l.latin.starts_with("Panthera ")), ("canine,canid,member of the dog family", |l| l.family == "Canidae"), ("bear", |l| l.family == "Ursidae"), ("ape", |l| APES.contains(&l.family)), ("great ape", |l| l.family == "Hominidae"), ("monkey", |l| ["Cercopithecidae", "Cebidae"].contains(&l.family)),
    ("shark", |l| ["Lamniformes", "Orectolobiformes"].contains(&l.order)), ("snake", |l| SNAKES.contains(&l.family)), ("lizard", |l| l.order == "Squamata" && !SNAKES.contains(&l.family)), ("hardwood", |l| l.class == "Magnoliopsida" && l.is_tree()), ("softwood,conifer", |l| l.class == "Pinopsida"),
];
pub fn group(t: &str) -> Option<Expr> {
    let t = fold(t.trim().trim_end_matches('?').trim());
    let t = ["a kind of ", "a type of ", "a ", "an ", "the "].iter().find_map(|a| t.strip_prefix(a)).unwrap_or(&t).trim_end_matches(" tree").trim_end_matches(" wood").to_string();
    let t = if t == "fungi" { "fungus".into() } else { t };
    let has = |t: &str| GROUPS.iter().find(|g| g.0.split(',').any(|n| n == t));
    has(&t).or_else(|| has(&singular(&t))).and_then(|g| g.0.split(',').next()).map(Expr::str)
}
pub fn is_group(e: &Expr) -> bool {
    e.as_str().and_then(group).is_some_and(|g| g == *e)
}
pub fn is_a(cx: &mut Cx, a: &[Expr]) -> R {
    let want = a[1].as_str().unwrap_or("");
    if text(&a[0]).filter(|t| lookup(t).is_none()).and_then(breed).is_some() {
        return is_a(cx, &[Expr::str("dog"), a[1].clone()]);
    }
    let (name, l) = find(cx, &a[0])?;
    let wood = ["hardwood", "softwood"].contains(&want);
    if wood && !l.is_tree() && l.class != "Pinopsida" {
        return cx.refuse(No::Input, say!("Hardwood and softwood are words for trees with broad leaves and for conifers, and {name} is neither", name));
    }
    let Some(g) = GROUPS.iter().find(|g| g.0.split(',').next() == Some(want)) else { return cx.refuse(No::Input, "This group is not in the table here") };
    if want == "big cat" && ["Acinonyx jubatus", "Puma concolor"].contains(&l.latin) {
        return cx.refuse(No::Undefined, say!("People do not agree here. Strictly the big cats are the lion, the tiger, the jaguar and the leopards; many count the {name} among them for its size", name));
    }
    let yes = (g.1)(l);
    cx.note(say!("Group of {name}: {kind}, in the family {family}", name, kind = l.kind(), family = l.family));
    if wood { cx.note("Hardwood is the wood of broadleaved trees and softwood the wood of conifers, whether it is hard or not: balsa is a hardwood") }
    if want == "monkey" && APES.contains(&l.family) { cx.note("It is an ape. Apes have no tail") }
    if want == "big cat" && l.family == "Felidae" { cx.note("The big cats are the genus Panthera: lion, tiger, jaguar, leopard and snow leopard") }
    if want == "great ape" && l.family == "Hylobatidae" { cx.note("Gibbons are the lesser apes") }
    if want == "bear" && l.latin == "Phascolarctos cinereus" { cx.note("The koala is a marsupial, although people call it a bear") }
    if want == "animal" && l.latin == "Homo sapiens" { cx.note("In biology: people belong to the primates") }
    done(Expr::bool(yes))
}
/// Everything the tables have about it, short.
pub fn about(cx: &mut Cx, a: &[Expr]) -> R {
    if let Some(p) = text(&a[0]).filter(|t| lookup(t).is_none()).and_then(crate::facts::prehistoric) {
        return crate::facts::lived(cx, &[p]);
    }
    if let Some(b) = text(&a[0]).filter(|t| lookup(t).is_none()).and_then(breed) {
        cx.note(TENG);
        return done(Expr::list(vec![rule("is a", Expr::str("breed of dog")), rule("species", Expr::str("Canis lupus familiaris")), rule("life expectancy at birth", years(b.2))]));
    }
    let l = species(cx, &a[0])?;
    let mut v = vec![rule("is a", Expr::str(l.kind())), rule("species", Expr::str(l.latin)), rule("family", Expr::str(l.family))];
    if let Some((x, y)) = masses(l) {
        if x == y { v.push(rule("weight", weight(x))) } else { v.extend([rule("weight, from", weight(x)), rule("weight, to", weight(y))]) }
    }
    if let Some(t) = typical(l) { v.push(rule(if t.2 == 0.0 { "typical age, more than" } else { "typical age" }, years(t.1))) }
    if let Some(r) = l.number(1) { v.push(rule("greatest recorded age", years(r))) }
    if let Some((d, _)) = carried(l) { v.push(rule("carries its young", quantity(digits(d, 3), "d"))) }
    if let Some(n) = l.number(3) { v.push(rule("eggs hatch after", quantity(digits(n, 3), "d"))) }
    if let Some(n) = l.number(4) { v.push(rule(if l.class == "Mammalia" { "young at once" } else { "eggs at once" }, digits(n, 2))) }
    if let Some(s) = SPEEDS.iter().find(|s| s.0 == l.latin) { v.push(rule("greatest speed", quantity(digits(s.1, 3), "km/h"))) }
    if v.len() > 3 { cx.note("Weights, times and numbers are means of grown animals in databases of 2009 and 2015") }
    done(Expr::list(v))
}

// ---------- legs and hearts ----------

pub fn legs(cx: &mut Cx, a: &[Expr]) -> R {
    if text(&a[0]).filter(|t| lookup(t).is_none()).and_then(breed).is_some() {
        return done(Expr::from(4));
    }
    let (name, l) = find(cx, &a[0])?;
    if l.kingdom != "Animalia" {
        return cx.refuse(No::Input, say!("There are no legs on {name}: it is no animal", name));
    }
    let (n, why) = match (l.class, l.order, l.family) {
        (_, _, "Phocidae" | "Otariidae" | "Odobenidae") => (4, "All four are flippers"),
        (_, "Sirenia", _) => (0, "It has two flippers and a tail"), (_, o, _) if o.starts_with("Cetacea") => (0, "It has flippers and a tail fluke. Its forefathers walked on land"),
        (_, "Chiroptera", _) => (2, "The arms have become wings"), (_, "Diprotodontia", "Macropodidae") => (4, "It hops on the two behind and leans on its tail"), ("Mammalia", _, _) if l.latin == "Homo sapiens" => (2, "And two arms"),
        (_, "Primates", _) => (4, "Two arms and two legs, if one counts as for people"), ("Mammalia" | "Amphibia", _, _) => (4, ""), ("Aves", _, _) => (2, "And two wings"),
        ("Reptilia", _, f) if SNAKES.contains(&f) => (0, ""), ("Reptilia", _, _) => (4, if l.order == "Testudines" && l.latin.starts_with("Chel") { "All four are flippers" } else { "" }), ("Insecta", _, _) => (6, "As every insect"), ("Arachnida", _, _) => (8, "As every spider, scorpion and grown tick; insects have 6"),
        ("Malacostraca", _, _) => (10, "Five pairs, with the claws"), ("Cephalopoda", "Octopoda", _) => (8, "They are called arms"), ("Cephalopoda", _, _) => (10, "Eight arms and two longer tentacles"), ("Asteroidea", _, _) => (5, "They are called arms, and some kinds have more"),
        ("Gastropoda", _, _) => (0, "It crawls on one broad foot"), ("Bivalvia", _, _) => (0, "It has one soft foot inside the shell"), _ => (0, ""),
    };
    if !why.is_empty() { cx.note(why) }
    done(Expr::from(n))
}
/// Arms are said of few animals; for the rest the word is a slip, and a number would be a guess at what was meant.
pub fn arms(cx: &mut Cx, a: &[Expr]) -> R {
    let (name, l) = find(cx, &a[0])?;
    let (n, why) = match (l.class, l.order, l.family) {
        ("Cephalopoda", "Octopoda", _) => (8, "They are its only limbs"), ("Cephalopoda", _, _) => (8, "And two longer tentacles"), ("Asteroidea", _, _) => (5, "Some kinds have more"), (_, "Primates", _) => (2, "And two legs"),
        _ => return cx.refuse(No::Input, say!("People do not speak of the arms of {name}. Ask how many legs it has", name)),
    };
    cx.note(why);
    done(Expr::from(n))
}
pub fn hearts(cx: &mut Cx, a: &[Expr]) -> R {
    if text(&a[0]).filter(|t| lookup(t).is_none()).and_then(breed).is_some() {
        return done(Expr::from(1));
    }
    let (name, l) = find(cx, &a[0])?;
    if l.kingdom != "Animalia" {
        return cx.refuse(No::Input, say!("There is no heart in {name}: it is no animal", name));
    }
    let (n, why) = match l.class {
        "Cephalopoda" => (3, "Two pump the blood through the gills and one through the body"), "Asteroidea" | "Scyphozoa" => (0, ""),
        "Mammalia" | "Aves" => (1, "With four chambers"), "Amphibia" => (1, "With three chambers"), "Reptilia" if l.order == "Crocodilia" => (1, "With four chambers"), "Reptilia" => (1, "With three chambers"),
        _ if l.kind() == "fish" => (1, "With two chambers that pump, one behind the other"),
        "Clitellata" => return cx.refuse(No::Unsupported, "Earthworms have no single heart: several pairs of vessels near the head pump the blood"),
        _ => (1, ""),
    };
    if !why.is_empty() { cx.note(why) }
    done(Expr::from(n))
}
