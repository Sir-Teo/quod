//! Days as they are written in other calendars, `15 Nisan 5787`, and the day of ours that they are.
use crate::calendar::*;
use crate::day::{date, day, number, within, MONTHS};
use quod_area::{fold, say, Cx, No, Out, R};

#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Cal {
    Hebrew,
    Islamic,
    Persian,
    Coptic,
    Ethiopian,
    Saka,
    French,
    Julian,
}
use Cal::*;
/// The months of each calendar in its order, with the other ways in which people write them. Folded, without apostrophes and
/// with spaces for hyphens.
const NAMES: &[(Cal, &[&str])] = &[
    (Hebrew, &["tishri|tishrei", "heshvan|cheshvan|marheshvan|marcheshvan", "kislev", "tevet|tebeth|teves", "shevat|shvat|shebat", "adar i|adar 1|adar rishon|adar aleph", "adar|adar ii|adar 2|adar sheni|adar bet", "nisan|nissan", "iyar|iyyar", "sivan", "tammuz|tamuz", "av|menachem av", "elul"]),
    (Islamic, &["muharram|moharram", "safar", "rabi al awwal|rabi i|rabi 1|rabi ul awwal|rabi ul awal|rabi al awal", "rabi al thani|rabi ii|rabi 2|rabi ul thani|rabi al akhir|rabi ul akhir", "jumada al awwal|jumada i|jumada 1|jumada al ula|jumada ul awwal", "jumada al thani|jumada ii|jumada 2|jumada al akhirah|jumada ul thani",
        "rajab", "shaban|shaaban", "ramadan|ramadhan|ramazan|ramzan", "shawwal|shawal", "dhu al qadah|dhul qadah|dhu al qidah|dhul qidah|zul qadah", "dhu al hijjah|dhul hijjah|dhu al hijja|dhul hijja|zul hijjah"]),
    (Persian, &["farvardin", "ordibehesht", "khordad", "tir", "mordad|amordad", "shahrivar", "mehr", "aban", "azar", "dey|dei", "bahman", "esfand"]),
    (Coptic, &["thout|tout|thoth", "paopi|baba", "hathor|hator", "koiak|kiahk", "tobi|toba", "meshir|amshir", "paremhat|baramhat", "parmouti|baramouda", "pashons|bashans", "paoni|paona", "epip|epep", "mesori|mesra", "pi kogi enavot|nasie"]),
    (Ethiopian, &["meskerem", "tekemt|tikimt", "hedar|hidar", "tahsas", "ter|tir ethiopian", "yekatit", "megabit", "miazia|miyazya", "genbot|ginbot", "sene", "hamle", "nehase|nehasse", "pagumen|pagume"]),
    (Saka, &["chaitra", "vaisakha|vaishakha", "jyaishtha|jyeshtha", "ashadha", "shravana|sravana", "bhadra|bhadrapada", "ashvin|ashvina", "kartik|kartika", "agrahayana|margashirsha", "pausha", "magha", "phalguna"]),
    (French, &["vendemiaire", "brumaire", "frimaire", "nivose", "pluviose", "ventose", "germinal", "floreal", "prairial", "messidor", "thermidor", "fructidor"]),
];
fn whole(t: &str) -> Option<i64> {
    let t = ["st", "nd", "rd", "th"].iter().find_map(|e| t.strip_suffix(e)).unwrap_or(t);
    t.parse().ok().filter(|_| t.len() < 5 && t.bytes().all(|b| b.is_ascii_digit()))
}
/// Calendar, year, month from 1, day.
fn parse(t: &str) -> Option<(Cal, i64, i64, i64)> {
    let low = fold(t).replace(['\u{2019}', '\'', '`', ',', '(', ')'], "").replace('-', " ");
    let mut v: Vec<&str> = low.split_whitespace().filter(|w| !matches!(*w, "of" | "the" | "year")).collect();
    // "25 october 1917 julian", "1 Ramadan 1448 AH"
    let julian = match v[..] { [.., "old", "style"] => 2, [.., "in", "julian", "calendar"] => 3, [.., "julian", "calendar"] => 2, [.., "julian" | "os"] => 1, _ => 0 };
    v.truncate(v.len() - julian);
    if julian == 0 && matches!(v.last(), Some(&("ah" | "hijri" | "saka" | "ap" | "am"))) {
        v.pop();
    }
    let (y, v) = v.split_last()?;
    let (y, n) = (whole(y).filter(|y| *y > 0 && !(julian == 0 && v.is_empty()))?, v.len());
    let (d, m) = if let Some(d) = v.first().and_then(|d| whole(d)) { (d, v[1..].join(" ")) } else { (v.last().and_then(|d| whole(d))?, v[..n - 1].join(" ")) };
    if julian > 0 {
        return crate::day::month(&m).map(|m| (Julian, y, m, d));
    }
    NAMES.iter().find_map(|(c, months)| months.iter().position(|n| n.split('|').any(|n| n == m)).map(|k| (*c, y, k as i64 + 1, d)))
}
pub fn is(t: &str) -> bool {
    t.len() < 60 && parse(t).is_some()
}
/// The month of a Hebrew year by its place in [`NAMES`]; a year without a second Adar has no Adar I.
const HEBREW: [&str; 13] = ["Tishri", "Heshvan", "Kislev", "Tevet", "Shevat", "Adar I", "Adar", "Nisan", "Iyar", "Sivan", "Tammuz", "Av", "Elul"];
/// Counted from day 0, or nothing if the calendar has no such day.
fn count(c: Cal, y: i64, m: i64, d: i64) -> Option<i64> {
    let same = |n: i64, v: [i64; 3]| (v == [y, m, d]).then_some(n);
    match c {
        Hebrew => {
            let n = from_hebrew(y, HEBREW[m as usize - 1], d);
            let (z, name, e) = hebrew(n);
            let adar = if m == 7 { name == "Adar" || name == "Adar II" } else { name == HEBREW[m as usize - 1] };
            (z == y && e == d && adar).then_some(n)
        }
        Islamic => { let n = from_islamic(y, m, d); same(n, islamic(n)) }
        Persian => { let n = persian_year(y) + if m < 7 { 31 * (m - 1) } else { 186 + 30 * (m - 7) } + d - 1; same(n, persian(n)?) }
        Coptic | Ethiopian => { let from = if c == Coptic { COPTIC.1 } else { ETHIOPIAN.1 }; let n = from_coptic(from, y, m, d); same(n, coptic(n, from)) }
        Saka => {
            let begin = number(y + 78, 3, 22 - crate::day::leap(y + 78) as i64);
            let n = begin + (1..m).map(|k| if k == 1 { 30 + crate::day::leap(y + 78) as i64 } else { 30 + (k < 7) as i64 }).sum::<i64>() + d - 1;
            same(n, saka(n))
        }
        French => { let n = number(1792, 9, 22) + (y - 1) * 365 + (y > 3) as i64 + (y > 7) as i64 + (y > 11) as i64 + 30 * (m - 1) + d - 1; same(n, french(n)?) }
        Julian => { let n = from_julian(y, m, d); same(n, julian(n)) }
    }
}
pub fn from_coptic(from: i64, y: i64, m: i64, d: i64) -> i64 {
    from + 365 * (y - 1) + y.div_euclid(4) + 30 * (m - 1) + d - 1
}
/// The day that such a text names, with what has to be said about it. Nothing if it is written in no calendar.
pub fn object(cx: &mut Cx, t: &str) -> Option<R> {
    let (c, y, m, d) = parse(t)?;
    let days = match c { Persian => !(1304..=1502).contains(&y), French => !(1..=14).contains(&y), Saka => y < 1879, _ => false };
    if days {
        return Some(cx.refuse(No::Unsupported, match c {
            Persian => "The Persian calendar has its present form since 1304, March 1925, and it is worked out here to the end of 1502",
            French => "This calendar was in force from 22 September 1792 to 31 December 1805, in the years 1 to 14",
            _ => "The national calendar of India is in use since 22 March 1957, the year 1879",
        }));
    }
    let Some(n) = (1..32).contains(&d).then(|| count(c, y, m, d)).flatten() else {
        return Some(cx.refuse(No::Input, say!("There is no such day in this calendar: {t}", t)));
    };
    if c == Hebrew && m == 7 && hebrew(n).1 == "Adar II" && !fold(t).contains("adar ") | !fold(t).split("adar ").nth(1).unwrap_or("").starts_with(['i', '2', 's', 'b']) {
        cx.note(say!("{y} has two months of Adar. This is in the second one; 30 days and less before it lies the same day of the first", y));
    }
    cx.note(match c {
        Hebrew => "From the Jewish calendar. The day begins in the evening before".into(),
        Islamic => say!("From the Islamic calendar by its reckoned tables. Its months begin when the new Moon has been seen, so the day can differ by one or two, and from country to country"),
        Persian => "From the Persian calendar, whose year begins at the spring equinox".into(),
        Coptic => "From the Coptic calendar".into(),
        Ethiopian => "From the Ethiopian calendar".into(),
        Saka => "From the national calendar of India".into(),
        French => "From the calendar of the French Revolution".into(),
        Julian => { let [a, b, e] = date(n); say!("{d} {m} {y} in the Julian calendar is {e} {n} {a} in the one of today", d, m = MONTHS[m as usize - 1], y, e, n = MONTHS[b as usize - 1], a) }
    });
    Some(within(cx, n).map(|n| Out::Done(day(n))))
}
