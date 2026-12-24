//! The formulas that are more than one line. Figures of an estimate are rounded to what the estimate can carry.
use quod_area::{draw::Picture, fold, say, Cx, No, Out, R};
use quod_expr::{Expr, Source};
use quod_num::Rat;
use std::sync::Arc;

fn done(e: Expr) -> R {
    Ok(Out::Done(e))
}
/// Where the formula was published.
fn paper(cx: &mut Cx, name: &str) {
    cx.source(Arc::new(Source::new(name, "the formula")));
}
fn rule(name: &str, v: Expr) -> Expr {
    Expr::call("Rule", vec![Expr::str(name), v])
}
/// `x` to so many places.
fn round(x: f64, places: u32) -> Expr {
    let p = 10i64.pow(places);
    Expr::rat(Rat::frac((x * p as f64 + 1e-9 * x.signum()).round() as i64, p))
}
fn quantity(x: f64, places: u32, unit: &str) -> Expr {
    Expr::call("Quantity", vec![round(x, places), Expr::str(unit)])
}
fn number(e: &Expr) -> Option<f64> {
    e.as_rat().map(|r| r.to_f64()).or(e.as_real()).filter(|x| x.is_finite())
}
fn plain(cx: &mut Cx, e: &Expr) -> R<f64> {
    let v = match number(e) { Some(x) => return Ok(x), None => cx.value(&Expr::call("N", vec![e.clone()]))? };
    match number(&v) { Some(x) => Ok(x), None => cx.refuse(No::Input, "This needs numbers") }
}
fn read(cx: &mut Cx, e: &Expr, unit: &str) -> R<f64> {
    let v = cx.value(&Expr::call("ConvertTo", vec![e.clone(), Expr::str(unit)]))?;
    match v.args_of("Quantity") { Some(q) => plain(cx, &q[0].clone()), None => cx.refuse(No::Input, say!("This needs a number of {unit}", unit)) }
}
/// Outside of these the formula was never tried, and a slip of the unit is likelier than such a person.
fn within(cx: &mut Cx, x: f64, [a, b]: [i64; 2], what: &str, unit: &str) -> R<f64> {
    if (a as f64..=b as f64).contains(&x) { Ok(x) } else { cx.refuse(No::Unsupported, say!("This formula is for {what} from {a} to {b}{unit}", what, a, b, unit)) }
}
struct Person {
    kg: f64,
    cm: f64,
    female: bool,
}
fn person(cx: &mut Cx, mass: &Expr, height: &Expr, sex: Option<&Expr>) -> R<Person> {
    let (kg, cm) = (read(cx, mass, "kg")?, read(cx, height, "cm")?);
    Ok(Person { kg: within(cx, kg, [25, 350], "a weight", " kg")?, cm: within(cx, cm, [120, 230], "a height", " cm")?, female: sex.is_some_and(female) })
}
fn female(e: &Expr) -> bool {
    e.as_str() == Some("female")
}
pub fn read_sex(t: &str) -> Option<Expr> {
    match fold(t.trim()).as_str() {
        "male" | "man" | "men" | "boy" | "son" | "m" | "males" => Some(Expr::str("male")),
        "female" | "woman" | "women" | "girl" | "daughter" | "f" | "females" => Some(Expr::str("female")),
        _ => None,
    }
}
pub fn read_unit(t: &str) -> Option<Expr> {
    let low = t.trim().to_lowercase().replace(['\u{b5}', '\u{3bc}'], "u");
    ["mg/dL", "g/dL", "ug/dL", "mg/L", "g/L", "mmol/L", "umol/L", "nmol/L"].iter().find(|u| u.to_lowercase() == low).map(|u| Expr::str(*u))
}
pub fn read_sight(t: &str) -> Option<Expr> {
    let t = t.trim();
    (t.split('/').count() == 2 && t.split('/').all(|p| p.trim().parse::<f64>().is_ok())).then(|| Expr::str(t))
}
const ADULTS: &str = "For adults who are not pregnant. It cannot tell muscles from fat, and it says little about one person alone";

// ---------- size and weight ----------

pub fn mass_class(cx: &mut Cx, a: &[Expr]) -> R {
    let x = plain(cx, &a[0])?;
    class_of(cx, x)
}
/// From the index before it is rounded: 24.97 is shown as 25.0, and it is no overweight.
pub fn class_of_body(cx: &mut Cx, a: &[Expr]) -> R {
    let x = index(cx, a)?;
    class_of(cx, x)
}
fn class_of(cx: &mut Cx, x: f64) -> R {
    paper(cx, "World Health Organization, Technical Report 894 (2000)");
    let x = within(cx, x, [8, 120], "an index", "")?;
    cx.note(ADULTS);
    cx.note("For people from Asia the World Health Organization names lower limits for action, 23 and 27.5");
    done(Expr::str(match x {
        x if x < 16.0 => "severe thinness",
        x if x < 17.0 => "moderate thinness",
        x if x < 18.5 => "mild thinness",
        x if x < 25.0 => "normal range",
        x if x < 30.0 => "overweight, pre-obese",
        x if x < 35.0 => "obese, class I",
        x if x < 40.0 => "obese, class II",
        _ => "obese, class III",
    }))
}
pub fn healthy_mass(cx: &mut Cx, a: &[Expr]) -> R {
    paper(cx, "World Health Organization, Technical Report 894 (2000)");
    let cm = read(cx, &a[0], "cm")?;
    let m = within(cx, cm, [140, 220], "adults with a height", " cm")? / 100.0;
    cx.note(ADULTS);
    cx.note("The class of the World Health Organization ends below an index of 25: the upper weight is where overweight begins");
    done(Expr::list(vec![rule("from", quantity(18.5 * m * m, 1, "kg")), rule("to", quantity(25.0 * m * m, 1, "kg"))]))
}
fn index(cx: &mut Cx, a: &[Expr]) -> R<f64> {
    let (kg, cm) = (read(cx, &a[0], "kg")?, read(cx, &a[1], "cm")?);
    let x = if cm > 0.0 { kg / (cm * cm) * 1e4 } else { 0.0 };
    if (8.0..=120.0).contains(&x) {
        return Ok(x);
    }
    // No other formula may answer this either
    cx.refuse(No::Undefined, if x < 8.0 { "No adult lives with such a small index. Look whether the weight and the height are right" } else { "No adult lives with such a large index. Look whether the weight and the height are right" })
}
pub fn mass_index(cx: &mut Cx, a: &[Expr]) -> R {
    let x = index(cx, a)?;
    cx.note("Rounded to one place. For adults: it cannot tell muscles from fat");
    done(round(x, 1))
}
/// With an age: the classes are those of adults.
pub fn index_at_age(cx: &mut Cx, a: &[Expr]) -> R {
    let (x, age) = (index(cx, a)?, plain(cx, &a[2])?);
    let age = within(cx, age, [2, 110], "people of an age", " years")?;
    cx.note(if age < 20.0 { "The classes of adults, such as 25 for overweight, do not hold for children and teenagers. For them the index is compared with a growth chart for age and sex" } else { "Rounded to one place. It cannot tell muscles from fat" });
    done(round(x, 1))
}
pub const SURFACE: &str = "Du Bois and Du Bois, Arch Intern Med 17 (1916) 863; Mosteller, N Engl J Med 317 (1987) 1098";
pub fn surface(cx: &mut Cx, a: &[Expr]) -> R {
    paper(cx, SURFACE);
    let p = person(cx, &a[0], &a[1], None)?;
    done(Expr::list(vec![
        rule("Du Bois", quantity(0.007184 * p.kg.powf(0.425) * p.cm.powf(0.725), 2, "m^2")),
        rule("Mosteller", quantity((p.kg * p.cm / 3600.0).sqrt(), 2, "m^2")),
    ]))
}
pub const LEAN_MASS: &str = "Boer, Am J Physiol 247 (1984) F632";
pub fn lean_mass(cx: &mut Cx, a: &[Expr]) -> R {
    paper(cx, LEAN_MASS);
    let p = person(cx, &a[0], &a[1], Some(&a[2]))?;
    let x = if p.female { 0.252 * p.kg + 0.473 * p.cm - 48.3 } else { 0.407 * p.kg + 0.267 * p.cm - 19.2 };
    if x <= 0.0 || x >= p.kg {
        return cx.refuse(No::Unsupported, "The formula does not fit such a body: the weight without fat would not lie between nothing and the whole weight");
    }
    cx.note("An estimate for adults by the formula of Boer (1984)");
    done(quantity(x, 1, "kg"))
}
fn fat(cx: &mut Cx, x: f64, by: &str) -> R {
    if !(2.0..=70.0).contains(&x) {
        return cx.refuse(No::Unsupported, "The formula does not fit these figures. Look whether they are all right");
    }
    cx.note(say!("An estimate for adults by {by}. For one person it can be off by 4 percent of the weight and more", by));
    done(quantity(x, 1, "%"))
}
pub const FAT_NAVY: &str = "Hodgdon and Beckett, Naval Health Research Center, reports 84-11 and 84-29 (1984)";
pub fn fat_navy(cx: &mut Cx, a: &[Expr]) -> R {
    paper(cx, FAT_NAVY);
    let (h, n, w) = (read(cx, &a[0], "cm")?, read(cx, &a[1], "cm")?, read(cx, &a[2], "cm")?);
    let hip = Some(read(cx, &a[4], "cm")?).filter(|x| *x > 0.0);
    let density = match (female(&a[3]), hip) {
        (true, None) => return cx.refuse(No::Input, "For women the method needs the hip as well: Hip -> 98 cm"),
        (true, Some(hip)) if w + hip > n => 1.29579 - 0.35004 * (w + hip - n).log10() + 0.221 * h.log10(),
        (false, _) if w > n => 1.0324 - 0.19077 * (w - n).log10() + 0.15456 * h.log10(),
        _ => return cx.refuse(No::Input, "The waist has to be larger than the neck"),
    };
    fat(cx, 495.0 / density - 450.0, "the method of the US Navy (Hodgdon and Beckett 1984)")
}
pub const FAT_INDEX: &str = "Deurenberg, Weststrate and Seidell, Br J Nutr 65 (1991) 105";
pub fn fat_index(cx: &mut Cx, a: &[Expr]) -> R {
    paper(cx, FAT_INDEX);
    let (x, age) = (plain(cx, &a[0])?, plain(cx, &a[1])?);
    let age = within(cx, age, [16, 90], "people of an age", " years")?;
    fat(cx, 1.2 * x + 0.23 * age - if female(&a[2]) { 0.0 } else { 10.8 } - 5.4, "the formula of Deurenberg (1991)")
}
pub const ADULT_HEIGHT: &str = "Tanner, Goldstein and Whitehouse, Arch Dis Child 45 (1970) 755";
pub fn adult_height(cx: &mut Cx, a: &[Expr]) -> R {
    paper(cx, ADULT_HEIGHT);
    let (x, y) = (read(cx, &a[0], "cm")?, read(cx, &a[1], "cm")?);
    let (x, y) = (within(cx, x, [120, 230], "parents with a height", " cm")?, within(cx, y, [120, 230], "parents with a height", " cm")?);
    let mid = (x + y + if female(&a[2]) { -13.0 } else { 13.0 }) / 2.0;
    cx.note("The middle of the parents by Tanner. About 95 of 100 children end up within 8.5 cm of it, and it knows nothing about this child");
    done(Expr::list(vec![rule("middle", quantity(mid, 1, "cm")), rule("from", quantity(mid - 8.5, 1, "cm")), rule("to", quantity(mid + 8.5, 1, "cm"))]))
}

// ---------- energy ----------

fn mifflin(p: &Person, age: f64) -> f64 {
    10.0 * p.kg + 6.25 * p.cm - 5.0 * age + if p.female { -161.0 } else { 5.0 }
}
fn grown(cx: &mut Cx, e: &Expr) -> R<f64> {
    let age = plain(cx, e)?;
    within(cx, age, [18, 100], "adults of an age", " years")
}
pub const RESTING: &str = "Mifflin and others, Am J Clin Nutr 51 (1990) 241; Harris and Benedict, Carnegie Institution 279 (1919)";
pub fn resting(cx: &mut Cx, a: &[Expr]) -> R {
    paper(cx, RESTING);
    let (p, age) = (person(cx, &a[0], &a[1], Some(&a[3]))?, grown(cx, &a[2])?);
    let hb = if p.female { 655.0955 + 9.5634 * p.kg + 1.8496 * p.cm - 4.6756 * age } else { 66.473 + 13.7516 * p.kg + 5.0033 * p.cm - 6.755 * age };
    cx.note("Two estimates for the same thing. One person in five or so lies more than 10 percent away from them");
    done(Expr::list(vec![rule("Mifflin and St Jeor", quantity(mifflin(&p, age), 0, "kcal/d")), rule("Harris and Benedict", quantity(hb, 0, "kcal/d"))]))
}
pub const DAILY: &str = "Mifflin and others, Am J Clin Nutr 51 (1990) 241; Human energy requirements, FAO, WHO and UNU (2004), table 5.1";
pub fn daily(cx: &mut Cx, a: &[Expr]) -> R {
    paper(cx, DAILY);
    let (p, age) = (person(cx, &a[0], &a[1], Some(&a[3]))?, grown(cx, &a[2])?);
    let [x, y] = match fold(a[4].as_str().unwrap_or("")).as_str() {
        "sedentary" | "light" | "low" | "sitting" => [1.4, 1.69],
        "active" | "moderate" | "moderately active" => [1.7, 1.99],
        "vigorous" | "heavy" | "very active" => [2.0, 2.4],
        _ => return cx.refuse(No::Input, "The activity is \"sedentary\", \"active\" or \"vigorous\""),
    };
    cx.note("The estimate of Mifflin and St Jeor for rest, times the range that FAO, WHO and UNU (2004) give for this kind of life");
    let e = mifflin(&p, age);
    // To ten kilocalories
    done(Expr::list(vec![rule("from", quantity((e * x / 10.0).round() * 10.0, 0, "kcal/d")), rule("to", quantity((e * y / 10.0).round() * 10.0, 0, "kcal/d"))]))
}
pub const WATER: &str = "EFSA Journal 8 (2010) 1459";
pub fn water(cx: &mut Cx, a: &[Expr]) -> R {
    paper(cx, WATER);
    cx.note("What the European Food Safety Authority (2010) calls adequate for adults, with the water in food, which is about a fifth. Heat, sport, fever, pregnancy and nursing need more; some illnesses of heart and kidneys less");
    let all = if female(&a[0]) { 2.0 } else { 2.5 };
    done(Expr::list(vec![rule("with the water in food", quantity(all, 1, "L")), rule("from drinks, about", quantity(all * 0.8, 1, "L"))]))
}
/// `145/95` is two pressures and no fraction.
pub fn read_pair(t: &str) -> Option<Expr> {
    let v: Vec<i64> = t.trim().split('/').map(|p| p.trim().parse().ok().filter(|n| (20..=300).contains(n))).collect::<Option<_>>()?;
    (v.len() == 2).then(|| Expr::ints(v))
}
pub fn is_pair(e: &Expr) -> bool {
    e.is_list() && e.len() == 2 && (0..2).all(|k| e.at(k).is_some_and(|x| number(&x).is_some()))
}
pub fn pressure_pair(cx: &mut Cx, a: &[Expr]) -> R {
    pressure_class(cx, &[a[0].at(0).unwrap_or(Expr::from(0)), a[0].at(1).unwrap_or(Expr::from(0))])
}
/// `5'9`, `170`, `1.75`: a height as people say it, without a unit
pub fn read_height(t: &str) -> Option<Expr> {
    let t = t.trim().trim_end_matches('"').trim_end_matches("''").replace('\u{2019}', "'").replace('\u{2032}', "'");
    if let Some((f, i)) = t.split_once('\'') {
        let (f, i) = (f.trim().parse::<i64>().ok()?, if i.trim().is_empty() { 0 } else { i.trim().parse::<i64>().ok()? });
        return ((3..=8).contains(&f) && (0..12).contains(&i)).then(|| Expr::call("Quantity", vec![Expr::from(12 * f + i), Expr::str("in")]));
    }
    let n = quod_area::unit::exact(&t)?;
    let unit = match number(&n)? { x if (100.0..=230.0).contains(&x) => "cm", x if (1.0..=2.3).contains(&x) => "m", _ => return None };
    Some(Expr::call("Quantity", vec![n, Expr::str(unit)]))
}
pub fn is_height(e: &Expr) -> bool {
    matches!(e.args_of("Quantity"), Some([_, u]) if matches!(u.as_str(), Some("in" | "cm" | "m")))
}
/// `0.8 permille`, `0.8 g/kg`
pub fn read_level(t: &str) -> Option<Expr> {
    let t = t.trim().to_lowercase();
    let n = ["permille", "per mille", "promille", "\u{2030}", "g/kg"].iter().find_map(|u| t.strip_suffix(u))?;
    quod_area::unit::exact(n.trim()).map(|n| Expr::call("Quantity", vec![n, Expr::str("g/kg")]))
}
pub fn is_level(e: &Expr) -> bool {
    matches!(e.args_of("Quantity"), Some([_, u]) if u.as_str() == Some("g/kg"))
}
pub const FEVER: &str = "NHS and CDC: fever begins at 38 \u{b0}C, which is 100.4 \u{b0}F; ICD-10 for hypothermia";
pub fn fever(cx: &mut Cx, a: &[Expr]) -> R {
    paper(cx, FEVER);
    let v = read(cx, &a[0], "degC")?;
    if !(20.0..=45.0).contains(&v) {
        return cx.refuse(No::Input, "This is no temperature of a living body");
    }
    cx.note("It depends on where it is measured: under the arm it is about half a degree lower than inside. For babies under three months 38 \u{b0}C is a reason to see a doctor at once");
    if !(35.0..40.0).contains(&v) {
        cx.note("Such a temperature is a reason to see a doctor soon");
    }
    done(Expr::str(match v { v if v < 35.0 => "too low, hypothermia", v if v < 37.5 => "no fever", v if v < 38.0 => "slightly raised, no fever yet", v if v < 40.0 => "fever", _ => "high fever" }))
}

// ---------- heart and training ----------

pub const PULSE: &str = "Tanaka, Monahan and Seals, J Am Coll Cardiol 37 (2001) 153";
pub fn pulse(cx: &mut Cx, a: &[Expr]) -> R {
    paper(cx, PULSE);
    let age = plain(cx, &a[0])?;
    let age = within(cx, age, [18, 90], "adults of an age", " years")?;
    cx.note("Rules for the average. The highest pulse of one person is often 10 beats above or below");
    done(Expr::list(vec![rule("220 minus age", quantity(220.0 - age, 0, "1/min")), rule("Tanaka", quantity(208.0 - 0.7 * age, 0, "1/min"))]))
}
pub const ZONES: &str = "CDC, Target heart rate; Karvonen, Ann Med Exp Biol Fenn 35 (1957) 307";
pub fn zones(cx: &mut Cx, a: &[Expr]) -> R {
    paper(cx, ZONES);
    let age = plain(cx, &a[0])?;
    let max = 220.0 - within(cx, age, [18, 90], "adults of an age", " years")?;
    let rest = plain(cx, &a[1])?;
    let at = |x: f64| quantity(rest + x * (max - rest), 0, "1/min");
    let v = if rest == 0.0 {
        cx.note("Parts of the highest pulse, which is taken as 220 minus age. With Resting -> 60 the pulse at rest is taken into account");
        [("moderate, from", 0.64), ("moderate, to", 0.76), ("vigorous, from", 0.77), ("vigorous, to", 0.93)]
    } else {
        within(cx, rest, [30, 110], "a pulse at rest", " beats per minute")?;
        cx.note("Parts of what lies between the pulse at rest and the highest pulse, by Karvonen, with 220 minus age for the highest");
        [("moderate, from", 0.40), ("moderate, to", 0.59), ("vigorous, from", 0.60), ("vigorous, to", 0.89)]
    };
    done(Expr::list(v.map(|(n, x)| rule(n, at(x))).to_vec()))
}
pub fn training(cx: &mut Cx, a: &[Expr]) -> R {
    paper(cx, ZONES);
    let (part, age, rest) = (plain(cx, &a[0])?, plain(cx, &a[1])?, plain(cx, &a[2])?);
    let max = 220.0 - within(cx, age, [18, 90], "adults of an age", " years")?;
    let rest = within(cx, rest, [30, 110], "a pulse at rest", " beats per minute")?;
    if !(0.3..=1.0).contains(&part) {
        return cx.refuse(No::Input, "The part of the heart rate reserve lies from 30 to 100 percent");
    }
    cx.note("By Karvonen, with 220 minus age for the highest pulse: the part is taken of what lies between the pulse at rest and the highest one. The same part of the highest pulse alone is a smaller number");
    done(quantity(rest + part * (max - rest), 0, "1/min"))
}
pub const ONE_REP: &str = "Epley (1985); Brzycki, JOPERD 64 (1993) 88";
pub fn one_rep(cx: &mut Cx, a: &[Expr]) -> R {
    paper(cx, ONE_REP);
    let kg = read(cx, &a[0], "kg")?;
    let Some(n) = a[1].as_i64().filter(|n| (1..=12).contains(n)) else { return cx.refuse(No::Unsupported, "These formulas are for 1 to 12 repetitions") };
    if n == 1 {
        return Ok(Out::Done(a[0].clone()));
    }
    let unit = a[0].args_of("Quantity").and_then(|q| q[1].as_str()).unwrap_or("kg").to_string();
    let one = read(cx, &Expr::call("Quantity", vec![Expr::from(1), Expr::str(&*unit)]), "kg")?;
    cx.note("Estimates. Lift such a weight only with somebody beside you");
    let v = [("Epley", kg * (1.0 + n as f64 / 30.0)), ("Brzycki", kg * 36.0 / (37 - n) as f64)];
    done(Expr::list(v.map(|(n, x)| rule(n, quantity(x / one, 1, &unit))).to_vec()))
}
pub const PRESSURE_CLASS: &str = "ESH guidelines, J Hypertens 41 (2023) 1874; ACC/AHA guideline (2017)";
pub fn pressure_class(cx: &mut Cx, a: &[Expr]) -> R {
    paper(cx, PRESSURE_CLASS);
    let (s, d) = (plain(cx, &a[0])?, plain(cx, &a[1])?);
    if !(50.0..=300.0).contains(&s) || !(20.0..=200.0).contains(&d) || d >= s {
        return cx.refuse(No::Undefined, if d > s { "The larger value comes first, such as 120 over 80 in mmHg. Look whether the two are swapped" } else { "These are no two values of a blood pressure in mmHg, such as 120 over 80" });
    }
    let class = |v: &[f64], x: f64| v.iter().filter(|l| x >= **l).count();
    let europe = class(&[120.0, 130.0, 140.0, 160.0, 180.0], s).max(class(&[80.0, 85.0, 90.0, 100.0, 110.0], d));
    let america = class(&[120.0, 130.0, 140.0], s).max(match class(&[80.0, 90.0], d) { 0 => 0, n => n + 1 });
    cx.note("For adults, measured at rest and on several days: one value alone settles nothing");
    if s >= 180.0 || d >= 120.0 {
        cx.note("So high a value needs a doctor soon, and at once if there is pain in the chest, trouble with breathing, seeing or speaking, or a numb side");
    }
    let mut e = ["optimal", "normal", "high normal", "hypertension grade 1", "hypertension grade 2", "hypertension grade 3"][europe].to_string();
    if s >= 140.0 && d < 90.0 {
        e.push_str(", isolated systolic");
    }
    if europe < 2 && (s < 90.0 || d < 60.0) {
        // Neither guideline has a class for it, and "optimal" it is not
        cx.note("Below 90 over 60 is often called low. That is nothing bad for somebody who feels well; with dizziness, fainting or cold skin it needs a doctor");
        return done(Expr::str("low, below the classes"));
    }
    done(Expr::list(vec![rule("European (ESH 2023)", Expr::str(e)), rule("American (ACC/AHA 2017)", Expr::str(["normal", "elevated", "hypertension stage 1", "hypertension stage 2"][america]))]))
}

// ---------- pregnancy ----------

pub const PREGNANCY_WEEK: &str = "ACOG Committee Opinion 700 (2017)";
pub fn pregnancy_week(cx: &mut Cx, a: &[Expr]) -> R {
    paper(cx, PREGNANCY_WEEK);
    let v = cx.value(&Expr::call("DateDifference", vec![a[0].clone(), a[1].clone()]))?;
    let Some(n) = v.args_of("Quantity").and_then(|q| number(&q[0])).map(|x| x.floor() as i64) else { return cx.refuse(No::Input, "This needs two days") };
    if !(0..=308).contains(&n) {
        return cx.refuse(No::Input, "The last period has to begin before this day, and at most 44 weeks before it");
    }
    cx.note(say!("This is week {k} of the pregnancy. It is counted from the first day of the last period, so two weeks more than since the beginning of the child", k = n / 7 + 1));
    let many = |n: i64, one: &str| format!("{n} {one}{}", if n == 1 { "" } else { "s" });
    done(Expr::str(format!("{} and {}", many(n / 7, "week"), many(n % 7, "day"))))
}

// ---------- alcohol ----------

pub const BLOOD_ALCOHOL: &str = "Widmark (1932); Jones, Forensic Sci Int 200 (2010) 1";
pub fn blood_alcohol(cx: &mut Cx, a: &[Expr]) -> R {
    paper(cx, BLOOD_ALCOHOL);
    let (g, kg, h) = (read(cx, &a[0], "g")?, read(cx, &a[1], "kg")?, read(cx, &a[3], "h")?);
    let kg = within(cx, kg, [35, 250], "a weight", " kg")?;
    if g < 0.0 || h < 0.0 {
        return cx.refuse(No::Input, "Neither the alcohol nor the time can be negative");
    }
    // The range is rounded outwards. Widmark's factors with their spread, and what is lost in an hour
    let [low, high] = if female(&a[2]) { [0.49, 0.60] } else { [0.59, 0.77] };
    let at = |r: f64, b: f64| (g / (kg * r) - b * h).max(0.0);
    cx.note("In grams of alcohol for a kilogram of blood. A rough estimate by Widmark: food, drinks taken slowly, medicines and habit change it");
    cx.note("Nobody can take from this that they may drive");
    done(Expr::list(vec![rule("from", quantity((at(high, 0.2) * 10.0).floor() / 10.0, 1, "g/kg")), rule("to", quantity((at(low, 0.1) * 10.0).ceil() / 10.0, 1, "g/kg"))]))
}
pub const SOBER: &str = "Jones, Forensic Sci Int 200 (2010) 1";
pub fn sober(cx: &mut Cx, a: &[Expr]) -> R {
    paper(cx, SOBER);
    let x = read(cx, &a[0], "g/kg")?;
    if !(0.0..=5.0).contains(&x) {
        return cx.refuse(No::Input, "This is no level of alcohol of somebody alive: 0.5 per mille is 0.5 g/kg");
    }
    cx.note("A body loses 0.1 to 0.2 g/kg in an hour, and neither coffee nor sleep makes it faster. Nobody can take from this that they may drive");
    done(Expr::list(vec![rule("from", quantity(x / 0.2, 1, "h")), rule("to", quantity(x / 0.1, 1, "h"))]))
}

// ---------- values from a laboratory ----------

/// Grams in a mole.
const SUBSTANCES: [(&str, f64); 12] = [("glucose|blood sugar|sugar", 180.156), ("cholesterol|ldl|hdl", 386.65), ("triglycerides", 885.4), ("creatinine", 113.12), ("urea", 60.056), ("uric acid", 168.11), ("bilirubin", 584.66), ("calcium", 40.078), ("magnesium", 24.305), ("iron", 55.845), ("lactate", 90.08), ("phosphate|phosphorus", 30.974)];
fn molar(cx: &mut Cx, name: &str) -> R<f64> {
    let low = fold(name);
    match SUBSTANCES.iter().find(|s| s.0.split('|').any(|n| n == low)) {
        Some(s) => Ok(s.1),
        None => cx.refuse(No::Input, say!("I have no molar mass for {name}. There are {all}", name, all = SUBSTANCES.map(|s| s.0.split('|').next().unwrap_or("")).join(", "))),
    }
}
/// A concentration in mg/dL, given as mass or as moles for a volume.
fn mg_dl(cx: &mut Cx, e: &Expr, molar: f64) -> R<f64> {
    if amount(e) { Ok(read(cx, e, "mmol/L")? * molar / 10.0) } else { read(cx, e, "mg/dL") }
}
/// Is this counted in moles?
fn amount(e: &Expr) -> bool {
    e.args_of("Quantity").and_then(|q| q[1].as_str()).is_some_and(|u| u.contains("mol"))
}
pub const LAB: &str = "IUPAC atomic weights; Tietz Textbook of Laboratory Medicine for the mean mass of triglycerides";
pub fn lab(cx: &mut Cx, a: &[Expr]) -> R {
    paper(cx, LAB);
    let m = molar(cx, a[0].as_str().unwrap_or(""))?;
    let x = mg_dl(cx, &a[1], m)?;
    let to = a[2].as_str().unwrap_or("").to_string();
    let (from, x) = if to.contains("mol") { ("mmol/L", x * 10.0 / m) } else { ("mg/dL", x) };
    let v = cx.value(&Expr::call("ConvertTo", vec![quantity(x * 1e6, 0, from), Expr::str(&*to)]))?;
    let Some(x) = v.args_of("Quantity").and_then(|q| number(&q[0])).map(|x| x / 1e6) else { return cx.refuse(No::Input, say!("{to} is no unit for a concentration", to)) };
    cx.note(say!("With {m} g in a mole. This only changes the unit, it judges nothing", m = format!("{m}")));
    if m == 60.056 {
        cx.note("This is urea. Laboratories in the United States give the nitrogen in it (BUN): in mg/dL that number is 2.14 times smaller");
    }
    // Four figures
    let places = (3 - x.abs().max(1e-6).log10().floor() as i32).clamp(0, 9);
    done(quantity(x, places as u32, &to))
}
/// 7 and 7 %, which is 0.07, are the same value of HbA1c.
fn percent(cx: &mut Cx, e: &Expr) -> R<f64> {
    let x = plain(cx, e)?;
    Ok(if x < 1.0 { 100.0 * x } else { x })
}
pub fn hba1c(cx: &mut Cx, a: &[Expr]) -> R {
    paper(cx, HBA1C);
    let x = percent(cx, &a[0])?;
    let x = within(cx, x, [3, 20], "a value of HbA1c in percent", "")?;
    done(round(10.93 * x - 23.5, 0))
}
pub const HBA1C: &str = "Hoelzel and others, Clin Chem 50 (2004) 166";
pub const MEAN_GLUCOSE: &str = "Nathan and others, Diabetes Care 31 (2008) 1473";
pub fn mean_glucose(cx: &mut Cx, a: &[Expr]) -> R {
    paper(cx, MEAN_GLUCOSE);
    let x = percent(cx, &a[0])?;
    let x = within(cx, x, [4, 16], "a value of HbA1c in percent", "")?;
    cx.note("The mean of about three months by the study ADAG (Nathan and others, 2008). In most people it lies within 15 percent");
    done(Expr::list(vec![rule("mg/dL", round(28.7 * x - 46.7, 0)), rule("mmol/L", round(1.59 * x - 2.59, 1))]))
}
pub const LDL: &str = "Friedewald, Levy and Fredrickson, Clin Chem 18 (1972) 499";
pub fn ldl(cx: &mut Cx, a: &[Expr]) -> R {
    paper(cx, LDL);
    let (t, h, g) = (mg_dl(cx, &a[0], 386.65)?, mg_dl(cx, &a[1], 386.65)?, mg_dl(cx, &a[2], 885.4)?);
    if g >= 400.0 {
        return cx.refuse(No::Unsupported, "The formula of Friedewald is for triglycerides below 400 mg/dL, which is 4.5 mmol/L");
    }
    let x = t - h - g / 5.0;
    if x <= 0.0 {
        return cx.refuse(No::Input, "These values do not go together: nothing would be left for the LDL");
    }
    cx.note("By Friedewald (1972), for blood taken before eating. For low LDL and high triglycerides it is too low");
    done(if amount(&a[0]) { quantity(x / 38.665, 1, "mmol/L") } else { quantity(x, 0, "mg/dL") })
}

// ---------- the clinic ----------

const KIDNEYS: &str = "For adults whose creatinine is steady. It is an estimate, and the dose of a medicine is for a doctor to say";
pub const CLEARANCE: &str = "Cockcroft and Gault, Nephron 16 (1976) 31";
pub fn clearance(cx: &mut Cx, a: &[Expr]) -> R {
    paper(cx, CLEARANCE);
    let (age, kg, c) = (grown(cx, &a[0])?, read(cx, &a[1], "kg")?, mg_dl(cx, &a[2], 113.12)?);
    let kg = within(cx, kg, [30, 250], "a weight", " kg")?;
    if !(0.2..=20.0).contains(&c) {
        return cx.refuse(No::Input, "The creatinine has to lie from 0.2 to 20 mg/dL, which is 18 to 1768 \u{b5}mol/L");
    }
    cx.note(KIDNEYS);
    done(quantity((140.0 - age) * kg / (72.0 * c) * if female(&a[3]) { 0.85 } else { 1.0 }, 0, "mL/min"))
}
pub const FILTRATION: &str = "Inker and others, N Engl J Med 385 (2021) 1737";
pub fn filtration(cx: &mut Cx, a: &[Expr]) -> R {
    paper(cx, FILTRATION);
    let (c, age) = (mg_dl(cx, &a[0], 113.12)?, grown(cx, &a[1])?);
    if !(0.2..=20.0).contains(&c) {
        return cx.refuse(No::Input, "The creatinine has to lie from 0.2 to 20 mg/dL, which is 18 to 1768 \u{b5}mol/L");
    }
    let (k, e, f) = if female(&a[2]) { (0.7, -0.241, 1.012) } else { (0.9, -0.302, 1.0) };
    cx.note("In mL/min for a body surface of 1.73 m\u{b2}");
    cx.note(KIDNEYS);
    done(round(142.0 * (c / k).min(1.0).powf(e) * (c / k).max(1.0).powf(-1.2) * 0.9938f64.powf(age) * f, 0))
}
pub const QT: &str = "Bazett, Heart 7 (1920) 353; Fridericia, Acta Med Scand 53 (1920) 469";
pub fn qt(cx: &mut Cx, a: &[Expr]) -> R {
    paper(cx, QT);
    let (qt, rr) = (read(cx, &a[0], "ms")?, read(cx, &a[1], "s")?);
    if !(0.2..=3.0).contains(&rr) || !(100.0..=1000.0).contains(&qt) {
        return cx.refuse(No::Input, "QT lies from 100 to 1000 ms, and the time from beat to beat from 0.2 to 3 s");
    }
    cx.note("Bazett gives too much at a fast pulse and too little at a slow one");
    done(Expr::list(vec![rule("Bazett", quantity(qt / rr.sqrt(), 0, "ms")), rule("Fridericia", quantity(qt / rr.cbrt(), 0, "ms"))]))
}
pub fn glasgow(cx: &mut Cx, a: &[Expr]) -> R {
    let v: Vec<i64> = a.iter().filter_map(|e| e.as_i64()).collect();
    match v[..] {
        [e, s, m] if (1..=4).contains(&e) && (1..=5).contains(&s) && (1..=6).contains(&m) => {
            cx.note("From 3 to 15. By custom 13 to 15 is a mild, 9 to 12 a moderate and 3 to 8 a severe injury of the brain");
            done(Expr::from(e + s + m))
        }
        _ => cx.refuse(No::Input, "Eyes count 1 to 4, speech 1 to 5 and movement 1 to 6"),
    }
}
pub fn apgar(cx: &mut Cx, a: &[Expr]) -> R {
    let v: Vec<i64> = a[0].args().iter().filter_map(|e| e.as_i64()).filter(|n| (0..=2).contains(n)).collect();
    if v.len() != 5 || a[0].len() != 5 {
        return cx.refuse(No::Input, "Five numbers of 0, 1 or 2: colour, pulse, reflexes, muscles, breathing");
    }
    cx.note("From 0 to 10, taken one and five minutes after birth. It is no forecast for the child");
    done(Expr::from(v.iter().sum::<i64>()))
}

// ---------- tests and chance ----------

fn shares(cx: &mut Cx, a: &[Expr]) -> R<Vec<f64>> {
    a.iter().map(|e| plain(cx, e)).collect()
}
/// Of 1000 people: ill and found, ill and missed, well and alarmed, well and left in peace.
fn thousand(v: &[f64]) -> [i64; 4] {
    let ill = (1000.0 * v[0]).round();
    let (found, alarmed) = ((ill * v[1]).round(), ((1000.0 - ill) * (1.0 - v[2])).round());
    [found, ill - found, alarmed, 1000.0 - ill - alarmed].map(|x| x as i64)
}
pub fn test_plot(cx: &mut Cx, a: &[Expr]) -> R {
    let v = shares(cx, a)?;
    let n = thousand(&v);
    let mut p = Picture::new([-0.5, 40.5], [-3.6, 25.5]);
    let kinds = [("series1", "ill, found"), ("series2", "ill, missed"), ("series3", "well, false alarm"), ("faint", "well")];
    let mut k = 0;
    for ((colour, _), many) in kinds.iter().zip(n) {
        for _ in 0..many {
            p = p.disc([(k % 40) as f64 + 0.5, 24.5 - (k / 40) as f64], 0.4, colour);
            k += 1;
        }
    }
    for (j, ((colour, name), many)) in kinds.iter().zip(n).enumerate() {
        let at = [20.0 * (j % 2) as f64 + 0.5, -1.2 - 1.5 * (j / 2) as f64];
        p = p.disc(at, 0.4, colour).text([at[0] + 0.8, at[1] - 0.4], format!("{many} {name}"), "ink", 1);
    }
    done(p.say(say!("Of 1000 people {found} are ill and found, {missed} ill and missed, {alarm} well and alarmed for nothing, {well} well and told so", found = n[0], missed = n[1], alarm = n[2], well = n[3])).done())
}
pub fn needed(cx: &mut Cx, a: &[Expr]) -> R {
    let d = a[1].as_rat().zip(a[0].as_rat()).map(|(y, x)| (&y.clone() - x).to_f64());
    let d = match d { Some(d) => d, None => { let v = shares(cx, a)?; v[1] - v[0] } };
    if d == 0.0 {
        return cx.refuse(No::Undefined, "There is no difference, so no number of people is enough");
    }
    if d < 0.0 {
        cx.note("More people are struck with the treatment than without: this is the number of people for one to be harmed");
    }
    // Rounded up, but 1/0.05 is 20 and not 21
    done(Expr::from((1.0 / d.abs() - 1e-9).ceil() as i64))
}

// ---------- eyes and ears ----------

pub fn acuity(cx: &mut Cx, a: &[Expr]) -> R {
    let t = a[0].as_str().unwrap_or("").replace(' ', "").replace(',', ".");
    let part = |t: &str| t.parse::<f64>().ok().filter(|x| *x > 0.0 && *x <= 2000.0);
    let v = match t.split_once('/') {
        Some((x, y)) => part(x).zip(part(y)).filter(|(x, _)| matches!(*x as i64, 20 | 6 | 5 | 4 | 3 | 10)).map(|(x, y)| x / y),
        None => part(&t),
    };
    let Some(v) = v.filter(|v| (0.005..=3.0).contains(v)) else { return cx.refuse(No::Input, "Write 20/40, 6/12 or 0.5") };
    let line = |of: f64| { let x = of / v; Expr::str(format!("{of}/{}", (x * 10.0).round() / 10.0)) };
    done(Expr::list(vec![rule("in feet", line(20.0)), rule("in metres", line(6.0)), rule("decimal", round(v, 3)), rule("logMAR", round(-v.log10() + 0.0, 2))]))
}
pub const NOISE: &str = "NIOSH publication 98-126 (1998); 29 CFR 1910.95";
pub fn noise(cx: &mut Cx, a: &[Expr]) -> R {
    paper(cx, NOISE);
    let l = plain(cx, &a[0])?;
    let l = within(cx, l, [80, 130], "a level of noise in dB(A)", "")?;
    let said = |h: f64| match h * 60.0 { m if m >= 60.0 => quantity(m / 60.0, 1, "h"), m if m >= 1.0 => quantity(m, 1, "min"), m => quantity(m * 60.0, 0, "s") };
    cx.note("In a day of work without protection. NIOSH, which looks after health, halves the time every 3 dB from 8 hours at 85; the law of the United States, OSHA, every 5 dB from 8 hours at 90");
    if l > 115.0 {
        cx.note("Above 115 dB(A) OSHA allows no steady noise at all");
    }
    let mut v = vec![rule("NIOSH", said(8.0 / 2f64.powf((l - 85.0) / 3.0)))];
    if l <= 115.0 {
        v.push(rule("OSHA", said(8.0 / 2f64.powf((l - 90.0) / 5.0))));
    }
    done(Expr::list(v))
}
