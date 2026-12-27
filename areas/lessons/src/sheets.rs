//! The table of lessons, sheets.txt, as values.
use quod_area::{pack, pack::Pack};
use std::sync::OnceLock;

/// Few questions need it, so the page fetches it when somebody opens a lesson.
static TEXT: Pack = pack!("sheets.txt");

pub struct Task {
    pub text: &'static str,
    /// The letter of its kind, and the answer.
    pub kind: char,
    pub answer: &'static str,
    /// What may stand behind the answer; the first one is what the answer is given in.
    pub units: Vec<&'static str>,
    /// The same question for the engine.
    pub call: &'static str,
    pub hints: Vec<&'static str>,
    pub way: &'static str,
    /// Wrong answers that are common, with what to say to them.
    pub slips: Vec<(&'static str, &'static str)>,
}
#[derive(Default)]
pub struct Sheet {
    pub name: &'static str,
    pub grades: [i64; 2],
    pub title: &'static str,
    pub goal: &'static str,
    pub needs: &'static str,
    pub read: &'static str,
    pub shown: (&'static str, &'static str),
    pub tasks: Vec<Task>,
    pub notes: &'static str,
}
fn halves(t: &'static str, at: &str) -> (&'static str, &'static str) {
    t.split_once(at).map_or((t, ""), |(a, b)| (a.trim(), b.trim()))
}
fn parsed(t: &'static str) -> Vec<Sheet> {
    let mut all: Vec<Sheet> = vec![];
    for l in t.lines().filter(|l| !l.starts_with('#')) {
        let (key, v) = l.split_at(l.len().min(1));
        let v = v.trim();
        if key == "@" {
            let mut p = v.split('|');
            let (name, grades, title) = (p.next().unwrap_or(""), halves(p.next().unwrap_or(""), "-"), p.next().unwrap_or(""));
            all.push(Sheet { name, grades: [grades.0, grades.1].map(|g| g.parse().unwrap_or(0)), title, ..Sheet::default() });
            continue;
        }
        let Some(s) = all.last_mut() else { continue };
        match key {
            "G" => s.goal = v,
            "N" => s.needs = v,
            "R" => s.read = v,
            "X" => s.shown = halves(v, " => "),
            "L" => s.notes = v,
            "T" => s.tasks.push(Task { text: v, kind: ' ', answer: "", units: vec![], call: "", hints: vec![], way: "", slips: vec![] }),
            _ => if let Some(t) = s.tasks.last_mut() {
                match key {
                    "A" => { t.kind = v.chars().next().unwrap_or(' '); t.answer = v[1..].trim() }
                    "U" => t.units = v.split('|').collect(),
                    "C" => t.call = v,
                    "H" => t.hints.push(v),
                    "W" => t.way = v,
                    _ => t.slips.push(halves(v, " => ")),
                }
            },
        }
    }
    all
}
pub fn all() -> &'static [Sheet] {
    static ALL: OnceLock<Vec<Sheet>> = OnceLock::new();
    ALL.get_or_init(|| parsed(TEXT.text()))
}
/// The names of the lessons with their grades and the words that people use for them, in the order in which they are taught. These
/// are known without the table, so that a question can be understood before it is there.
pub const NAMES: [(&str, [i64; 2], &str); 20] = [
    ("mental arithmetic", [2, 4], "adding|addition|subtraction|subtracting|adding and subtracting|addition and subtraction|taking away|plus and minus|mental maths|mental math|arithmetic"),
    ("multiplication", [3, 5], "multiplying|long multiplication|times|multiplying large numbers|multiplying in parts"),
    ("division", [3, 5], "dividing|long division|division with remainder|remainders|sharing"),
    ("equal fractions", [4, 6], "equivalent fractions|simplifying fractions|what a fraction is|what is a fraction|introduction to fractions|comparing fractions|reducing fractions"),
    ("adding fractions", [5, 7], "add fractions|add and subtract fractions|adding and subtracting fractions|subtracting fractions|addition of fractions|adding and taking away fractions|common denominators"),
    ("multiplying fractions", [6, 7], "multiply fractions|divide fractions|dividing fractions|multiplying and dividing fractions|multiplication of fractions|division of fractions"),
    ("decimals", [4, 6], "decimal numbers|decimal|decimal fractions"),
    ("percentages", [6, 8], "percent|percents|percentage|per cent|percentage calculations"),
    ("ratios", [6, 8], "ratio|proportion|proportions|ratio and proportion|ratios and proportions|rule of three|sharing in a ratio|scale"),
    ("negative numbers", [6, 7], "integers|whole numbers below zero|numbers below zero|negatives|signed numbers|directed numbers"),
    ("order of operations", [5, 7], "bodmas|pemdas|bidmas|brackets first|which part comes first"),
    ("area and perimeter", [4, 6], "area|perimeter|perimeter and area|rectangles|areas"),
    ("linear equations", [7, 9], "equations|solving equations|equation|simple equations|solving linear equations|finding x"),
    ("straight lines", [8, 9], "straight line graphs|linear functions|slope|gradient|slopes|gradients|linear graphs|lines|y = mx + b|y = mx + c|slope and intercept|the slope of a line|slope of a line|find the slope of a line"),
    ("powers and roots", [8, 9], "powers|roots|exponents|square roots|indices|exponent rules|laws of indices|square root"),
    ("pythagoras", [8, 9], "the theorem of pythagoras|pythagoras theorem|pythagoras' theorem|pythagorean theorem|the pythagorean theorem|right triangles|right angled triangles"),
    ("circles", [7, 9], "circle|area of a circle|circumference|pi|area and circumference of a circle"),
    ("averages", [6, 8], "average|mean and median|mean|median|mean, median and mode|statistics"),
    ("chance", [6, 9], "probability|probabilities|chances|dice and coins"),
    ("quadratic equations", [9, 10], "quadratics|quadratic|quadratic equation|the quadratic formula|quadratic formula|solving quadratics|solving quadratic equations|completing the square|factoring quadratics"),
];
pub fn find(name: &str) -> Option<&'static Sheet> {
    let k = NAMES.iter().position(|n| n.0 == name)?;
    all().get(k)
}
