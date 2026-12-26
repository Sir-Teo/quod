//! School knowledge of the human body, animals of the past, and to which class a medicine belongs. Nothing here says what to
//! take, how much of it, or whether something is safe.
use crate::genes::{done, rule};
use quod_area::unit::{number, quantity};
use quod_area::{fold, Cx, No, R};
use quod_expr::Expr;

const SEER: &str = "U.S. National Cancer Institute, SEER training modules, public domain";
const PLUS: &str = "MedlinePlus of the U.S. National Library of Medicine, public domain";
/// Names, from, to (the same where there is one figure), unit, what to say, source.
type Fact = (&'static str, f64, f64, &'static str, &'static str, &'static str);
const PARTS: &[Fact] = &[
    ("bones|bone", 206.0, 206.0, "", "In a grown person: 80 in the head and trunk, 126 in the limbs. Babies have more, and some of them grow together", SEER),
    ("teeth|permanent teeth|adult teeth|tooth", 32.0, 32.0, "", "In a grown person, with four wisdom teeth, which many people do not have", SEER),
    ("ribs|rib", 24.0, 24.0, "", "Twelve pairs, in men and women alike", SEER),
    ("chromosomes|chromosome", 46.0, 46.0, "", "23 pairs in nearly every cell", PLUS),
    ("pairs of chromosomes|chromosome pairs", 23.0, 23.0, "", "46 single ones", PLUS),
    ("genes|gene", 20000.0, 25000.0, "", "Those that carry the plan of a protein, by estimates", PLUS),
    ("heart chambers|chambers|chambers of the heart|chambers in the heart", 4.0, 4.0, "", "Two atria above and two ventricles below", SEER),
    ("litres of blood|blood|liters of blood|blood volume", 5.0, 5.0, "L", "In a grown person of 70 kg; about 8 % of the weight, so small people have less and large people more", SEER),
];
const MEASURES: &[Fact] = &[
    ("body temperature|temperature|normal temperature|normal body temperature|average body temperature", 37.0, 37.0, "degC", "The average that is taught. From 36.5 to 37.3 \u{b0}C (97.8 to 99.1 \u{b0}F) is normal at rest, lower in the morning than in the evening", PLUS),
    ("pulse|resting pulse|heart rate|resting heart rate|normal pulse|heartbeats per minute", 60.0, 100.0, "1/min", "For a grown person at rest. Trained people are often below it, children above", PLUS),
    ("breathing rate|breaths|respiratory rate|breaths per minute|normal breathing rate", 12.0, 18.0, "1/min", "For a grown person at rest", PLUS),
];
fn row(rows: &'static [Fact], t: &str) -> Option<Expr> {
    let t = fold(t.trim().trim_end_matches('?').trim());
    rows.iter().find(|f| f.0.split('|').any(|n| n == t)).and_then(|f| f.0.split('|').next()).map(Expr::str)
}
/// `bones`, `litres of blood`: the first name of the row.
pub fn part(t: &str) -> Option<Expr> {
    row(PARTS, t)
}
pub fn is_part(e: &Expr) -> bool {
    e.as_str().and_then(part).is_some_and(|b| b == *e)
}
/// `pulse`, `body temperature`.
pub fn measure(t: &str) -> Option<Expr> {
    row(MEASURES, t)
}
pub fn is_measure(e: &Expr) -> bool {
    e.as_str().and_then(measure).is_some_and(|b| b == *e)
}
fn plain(v: f64, u: &str) -> Expr {
    quantity(number(&v.to_string()).map_or(Expr::real(v), Expr::rat), u)
}
pub fn body_fact(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(f) = PARTS.iter().chain(MEASURES).find(|f| f.0.split('|').next() == a[0].as_str()) else { return cx.refuse(No::Input, "This is not among the facts about the body here") };
    cx.note(f.4);
    cx.note(f.5);
    if !f.3.is_empty() { cx.note("Common knowledge and no advice: with a question about your own health ask a doctor") }
    done(if f.1 == f.2 { plain(f.1, f.3) } else { Expr::list(vec![rule("from", plain(f.1, f.3)), rule("to", plain(f.2, f.3))]) })
}

// ---------- the past ----------

/// Epochs with the ages of the International Chronostratigraphic Chart v2023/09, in millions of years.
const EPOCHS: &[(&str, f64, f64)] = &[("Late Triassic", 237.0, 201.4), ("Early Jurassic", 201.4, 174.7), ("Late Jurassic", 161.5, 145.0), ("Early Cretaceous", 145.0, 100.5), ("Late Cretaceous", 100.5, 66.0)];
/// Name, other names, epoch, whether it is a dinosaur, what it was.
type Past = (&'static str, &'static str, usize, bool, &'static str);
const PAST: &[Past] = &[
    ("tyrannosaurus rex", "t rex|t. rex|t-rex|trex|tyrannosaurus", 4, true, "A meat eater on two legs"), ("triceratops", "", 4, true, "A plant eater with three horns"), ("velociraptor", "raptor", 4, true, "A small meat eater with feathers"), ("spinosaurus", "", 4, true, "A large hunter near the water, with a sail on its back"),
    ("ankylosaurus", "", 4, true, "A plant eater in armour, with a club on its tail"), ("parasaurolophus", "", 4, true, "A plant eater with a long hollow crest"), ("iguanodon", "", 3, true, "A plant eater with a spike for a thumb"), ("deinonychus", "", 3, true, "A hunter with a large claw on each foot"),
    ("stegosaurus", "", 2, true, "A plant eater with plates along its back"), ("brachiosaurus", "", 2, true, "A long-necked plant eater"), ("diplodocus", "", 2, true, "A long-necked plant eater"), ("apatosaurus", "brontosaurus", 2, true, "A long-necked plant eater. Some keep Brontosaurus as a genus of its own"), ("allosaurus", "", 2, true, "A large meat eater"),
    ("compsognathus", "", 2, true, "A meat eater of the size of a chicken or a turkey"), ("archaeopteryx", "", 2, true, "With feathers and teeth, between the small meat eaters and the birds"), ("dilophosaurus", "", 1, true, "A meat eater with two crests"), ("plateosaurus", "", 0, true, "An early plant eater with a long neck"), ("coelophysis", "", 0, true, "A slim early meat eater"),
    ("pteranodon", "", 4, false, "A flying reptile, not a dinosaur"), ("pterodactylus", "pterodactyl", 2, false, "A flying reptile, not a dinosaur"), ("mosasaurus", "", 4, false, "A large swimming lizard, not a dinosaur"),
];
fn past(t: &str) -> Option<&'static Past> {
    let t = fold(t.trim().trim_end_matches('?').trim());
    let t = ["a ", "an ", "the "].iter().find_map(|a| t.strip_prefix(a)).unwrap_or(&t);
    PAST.iter().find(|p| p.0 == t || p.1.split('|').any(|n| n == t && !n.is_empty()))
}
/// For the index: a text without one of these is none of this kind.
pub fn past_names(f: &mut dyn FnMut(&str)) {
    PAST.iter().for_each(|p| p.1.split('|').chain([p.0]).for_each(&mut *f))
}
pub fn prehistoric(t: &str) -> Option<Expr> {
    past(t).map(|p| Expr::str(p.0))
}
pub fn epoch(t: &str) -> Option<&'static str> {
    past(t).map(|p| EPOCHS[p.2].0)
}
pub fn is_prehistoric(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| past(t).is_some_and(|p| p.0 == t))
}
const CHART: &str = "Ages from the International Chronostratigraphic Chart of 2023. It lived somewhere within this epoch, not all through it";
pub fn lived(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(p) = a[0].as_str().and_then(past) else { return cx.refuse(No::Input, "This animal of the past is not in the table here") };
    let e = EPOCHS[p.2];
    let old = |v: f64| quantity(quod_area::unit::number(&format!("{}", v * 1e6)).map_or(Expr::real(v), Expr::rat), "yr");
    cx.note(p.4);
    cx.note(CHART);
    done(Expr::list(vec![rule("epoch", Expr::str(e.0)), rule("began, years ago", old(e.1)), rule("ended, years ago", old(e.2)), rule("dinosaur", Expr::bool(p.3))]))
}
pub fn is_dinosaur(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(p) = a[0].as_str().and_then(past) else { return cx.refuse(No::Input, "This animal of the past is not in the table here") };
    cx.note(p.4);
    done(Expr::bool(p.3))
}
/// Names, years ago, what to say.
const GONE: &[(&str, i64, &str)] = &[
    ("dinosaurs|dinosaur|non-avian dinosaurs", 66_000_000, "At the end of the Cretaceous, after a large asteroid had hit the earth. Birds are their living descendants. Age from the International Chronostratigraphic Chart of 2023"),
    ("mammoths|mammoth|woolly mammoth|woolly mammoths", 4000, "The last ones lived on Wrangel Island north of Siberia, by the U.S. National Park Service. On the mainland most were gone about 10,000 years ago"),
];
pub fn gone(t: &str) -> Option<Expr> {
    let t = fold(t.trim().trim_end_matches('?').trim());
    let t = t.strip_prefix("the ").unwrap_or(&t);
    GONE.iter().find(|g| g.0.split('|').any(|n| n == t)).and_then(|g| g.0.split('|').next()).map(Expr::str)
}
pub fn is_gone(e: &Expr) -> bool {
    e.as_str().and_then(gone).is_some_and(|g| g == *e)
}
pub fn died_out(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(g) = GONE.iter().find(|g| g.0.split('|').next() == a[0].as_str()) else { return cx.refuse(No::Input, "When this animal died out is not in the table here") };
    cx.note("So many years ago, about");
    cx.note(g.2);
    done(quantity(Expr::from(g.1), "yr"))
}

// ---------- medicines ----------

/// Names, the class as the labels say it, groups in everyday words. From the labels of single substances in openFDA (U.S. Food
/// and Drug Administration, public domain, CC0 1.0), read in December 2026.
const MEDICINES: &[(&str, &str, &str)] = &[
    ("ibuprofen", "nonsteroidal anti-inflammatory drug (NSAID)", "nsaid|anti-inflammatory|painkiller"), ("naproxen", "nonsteroidal anti-inflammatory drug (NSAID)", "nsaid|anti-inflammatory|painkiller"), ("diclofenac", "nonsteroidal anti-inflammatory drug (NSAID)", "nsaid|anti-inflammatory|painkiller"), ("aspirin|acetylsalicylic acid", "nonsteroidal anti-inflammatory drug (NSAID) and platelet aggregation inhibitor", "nsaid|anti-inflammatory|painkiller|antiplatelet|blood thinner"),
    ("paracetamol|acetaminophen|tylenol", "pain reliever and fever reducer", "painkiller"), ("morphine", "opioid agonist", "opioid|painkiller"), ("codeine", "opioid agonist", "opioid|painkiller"), ("tramadol", "opioid agonist", "opioid|painkiller"), ("fentanyl", "opioid agonist", "opioid|painkiller"), ("oxycodone", "opioid agonist", "opioid|painkiller"),
    ("amoxicillin", "penicillin-class antibacterial", "antibiotic"), ("azithromycin", "macrolide antibacterial", "antibiotic"), ("clarithromycin", "macrolide antibacterial", "antibiotic"), ("cephalexin|cefalexin", "cephalosporin antibacterial", "antibiotic"), ("ciprofloxacin", "fluoroquinolone antibacterial", "antibiotic"), ("doxycycline", "tetracycline-class antibacterial", "antibiotic"),
    ("metformin", "biguanide, for blood sugar in type 2 diabetes", "diabetes drug"), ("insulin glargine", "long-acting insulin", "diabetes drug|hormone"), ("omeprazole", "proton pump inhibitor", "proton pump inhibitor|acid reducer"), ("pantoprazole", "proton pump inhibitor", "proton pump inhibitor|acid reducer"), ("famotidine", "histamine-2 receptor antagonist", "h2 blocker|acid reducer"),
    ("loratadine", "antihistamine", "antihistamine"), ("cetirizine", "antihistamine", "antihistamine"), ("diphenhydramine", "antihistamine", "antihistamine"), ("montelukast", "leukotriene receptor antagonist", ""), ("albuterol|salbutamol", "beta-2 adrenergic agonist, a bronchodilator", "bronchodilator"),
    ("atorvastatin", "HMG-CoA reductase inhibitor (statin)", "statin"), ("simvastatin", "HMG-CoA reductase inhibitor (statin)", "statin"), ("rosuvastatin", "HMG-CoA reductase inhibitor (statin)", "statin"),
    ("lisinopril", "angiotensin converting enzyme (ACE) inhibitor", "ace inhibitor"), ("ramipril", "angiotensin converting enzyme (ACE) inhibitor", "ace inhibitor"), ("valsartan", "angiotensin 2 receptor blocker", ""), ("amlodipine", "calcium channel blocker", ""),
    ("metoprolol", "beta-adrenergic blocker", "beta blocker"), ("bisoprolol", "beta-adrenergic blocker", "beta blocker"), ("propranolol", "beta-adrenergic blocker", "beta blocker"), ("atenolol", "beta-adrenergic blocker", "beta blocker"), ("hydrochlorothiazide", "thiazide diuretic", "diuretic"), ("furosemide", "loop diuretic", "diuretic"), ("spironolactone", "aldosterone antagonist, a diuretic that keeps potassium", "diuretic"),
    ("warfarin", "vitamin K antagonist, an anticoagulant", "anticoagulant|blood thinner"), ("heparin", "anticoagulant", "anticoagulant|blood thinner"), ("apixaban", "factor Xa inhibitor, an anticoagulant", "anticoagulant|blood thinner"), ("rivaroxaban", "factor Xa inhibitor, an anticoagulant", "anticoagulant|blood thinner"), ("clopidogrel", "P2Y12 platelet inhibitor", "antiplatelet|blood thinner"), ("levothyroxine", "synthetic thyroid hormone (T4)", "hormone"),
    ("prednisone", "corticosteroid", "steroid|anti-inflammatory|hormone"), ("prednisolone", "corticosteroid", "steroid|anti-inflammatory|hormone"), ("hydrocortisone", "corticosteroid", "steroid|anti-inflammatory|hormone"), ("dexamethasone", "corticosteroid", "steroid|anti-inflammatory|hormone"),
    ("sertraline", "selective serotonin reuptake inhibitor (SSRI)", "ssri|antidepressant"), ("fluoxetine|prozac", "selective serotonin reuptake inhibitor (SSRI)", "ssri|antidepressant"), ("escitalopram", "selective serotonin reuptake inhibitor (SSRI)", "ssri|antidepressant"), ("citalopram", "serotonin reuptake inhibitor", "ssri|antidepressant"),
    ("venlafaxine", "serotonin and norepinephrine reuptake inhibitor (SNRI)", "antidepressant"), ("duloxetine", "serotonin and norepinephrine reuptake inhibitor (SNRI)", "antidepressant"), ("amitriptyline", "antidepressant with sedative effects", "antidepressant"), ("diazepam|valium", "benzodiazepine", "benzodiazepine|anticonvulsant"), ("alprazolam|xanax", "benzodiazepine", "benzodiazepine"), ("lorazepam", "benzodiazepine", "benzodiazepine|anticonvulsant"),
    ("risperidone", "atypical antipsychotic", "antipsychotic"), ("olanzapine", "atypical antipsychotic", "antipsychotic"), ("carbamazepine", "anticonvulsant", "anticonvulsant"), ("tamsulosin", "alpha-1 adrenoceptor antagonist", ""), ("allopurinol", "xanthine oxidase inhibitor", ""),
];
/// Everyday words for the groups, the first is the one that is kept. Two words share a group only where every medicine above
/// belongs to both: aspirin and clopidogrel thin the blood, as people say, and are no anticoagulants.
const KINDS: &[&str] = &["nsaid|nsaids|nonsteroidal anti-inflammatory drug", "anti-inflammatory|anti inflammatory|anti-inflammatory drug", "painkiller|pain reliever|pain killer|analgesic", "opioid|narcotic", "antibiotic|antibacterial", "diabetes drug|diabetes medicine", "acid reducer", "proton pump inhibitor|ppi", "h2 blocker|h2 antagonist|h2 receptor antagonist|h2 receptor blocker", "antihistamine", "bronchodilator", "statin|cholesterol drug", "ace inhibitor",
    "beta blocker|beta-blocker|betablocker", "diuretic|water pill", "blood thinner", "anticoagulant", "antiplatelet|antiplatelet drug|platelet inhibitor", "hormone", "steroid|corticosteroid|cortisone", "ssri", "antidepressant", "benzodiazepine|benzo", "antipsychotic", "anticonvulsant|antiepileptic"];
/// For the index: a text without one of these is none of this kind.
pub fn medicine_names(f: &mut dyn FnMut(&str)) {
    MEDICINES.iter().flat_map(|m| m.0.split('|')).for_each(f)
}
fn drug(t: &str) -> Option<&'static (&'static str, &'static str, &'static str)> {
    let t = fold(t.trim().trim_end_matches('?').trim());
    MEDICINES.iter().find(|m| m.0.split('|').any(|n| n == t))
}
pub fn medicine(t: &str) -> Option<Expr> {
    drug(t).and_then(|m| m.0.split('|').next()).map(Expr::str)
}
pub fn is_medicine(e: &Expr) -> bool {
    e.as_str().and_then(medicine).is_some_and(|m| m == *e)
}
pub fn drug_kind(t: &str) -> Option<Expr> {
    let t = fold(t.trim().trim_end_matches('?').trim());
    let t = ["a kind of ", "a type of ", "a ", "an "].iter().find_map(|a| t.strip_prefix(a)).unwrap_or(&t);
    KINDS.iter().find(|k| k.split('|').any(|n| n == t || t.strip_suffix('s') == Some(n))).and_then(|k| k.split('|').next()).map(Expr::str)
}
pub fn is_drug_kind(e: &Expr) -> bool {
    e.as_str().and_then(drug_kind).is_some_and(|k| k == *e)
}
const NO_ADVICE: &str = "Only which class it belongs to, from its label (openFDA, U.S. Food and Drug Administration). Whether, how much and with what else to take it is a question for a doctor or a pharmacist";
pub fn drug_class(cx: &mut Cx, a: &[Expr]) -> R {
    let Some(m) = a[0].as_str().and_then(drug) else { return cx.refuse(No::Input, "This medicine is not in the table here") };
    cx.note(NO_ADVICE);
    done(Expr::str(m.1))
}
pub fn is_drug_of(cx: &mut Cx, a: &[Expr]) -> R {
    let (Some(m), Some(k)) = (a[0].as_str().and_then(drug), a[1].as_str()) else { return cx.refuse(No::Input, "This medicine is not in the table here") };
    cx.note(m.1);
    if k == "blood thinner" && m.2.contains("antiplatelet") { cx.note("People call it a blood thinner because it keeps the platelets from sticking together. It is no anticoagulant like warfarin") }
    cx.note(NO_ADVICE);
    done(Expr::bool(m.2.split('|').any(|x| x == k)))
}
