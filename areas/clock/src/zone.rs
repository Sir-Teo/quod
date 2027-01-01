//! Which place keeps which time. The table is made by tools/zones.py from the time zone database of IANA and the towns of
//! GeoNames; it is read when the first question needs it.
use crate::day::{date, days, number, weekday, DAY};
use quod_area::{fold, pack, say, Pack, Cx, No, R};
use quod_expr::{Expr, Source};
use std::collections::HashMap;
use std::sync::{Arc, OnceLock};

static TEXT: Pack = pack!("zones.txt");
/// The table goes from here to the last year; what is later than now follows the rules of today.
pub const YEARS: std::ops::RangeInclusive<i64> = 2000..=2099;
#[derive(Clone, Debug, PartialEq)]
pub struct Kind {
    /// Seconds ahead of universal time.
    pub ahead: i64,
    pub summer: bool,
    pub letters: String,
}
/// One history of changes, which many zones can share.
pub struct History {
    kinds: Vec<Kind>,
    /// Moments, in seconds since day 0, and the kind of time from then on.
    changes: Vec<(i64, usize)>,
}
struct Row {
    name: &'static str,
    history: usize,
}
pub struct Zones {
    pub edition: &'static str,
    histories: Vec<History>,
    rows: Vec<Row>,
    /// Folded names of towns, countries, parts of countries and zones to rows.
    places: HashMap<String, Vec<usize>>,
}
#[derive(Clone)]
pub struct Place {
    /// As it is shown: "New York"
    pub name: String,
    /// "America/New_York", or empty for a time without a place, such as UTC+2.
    pub zone: &'static str,
    keeps: Keeps,
}
#[derive(Clone)]
enum Keeps {
    History(usize),
    Fixed(Kind),
}
/// `M3.2.0/2` as a moment on the clock of the place: the second Sunday (0) of March at 2 o'clock.
fn rule(t: &str, y: i64) -> Option<i64> {
    let (d, h) = t.split_once('/').unwrap_or((t, "2"));
    let v: Vec<i64> = d.strip_prefix('M')?.split('.').map(|x| x.parse().ok()).collect::<Option<_>>()?;
    let [m, k, w] = v[..] else { return None };
    let first = crate::feast::from(number(y, m, 1), (w + 6) % 7);
    let n = first + 7 * (k - 1);
    let n = if n >= number(y, m, 1) + days(y, m) { n - 7 } else { n };
    debug_assert!(weekday(n) == (w + 6) % 7);
    Some(n * DAY + offset(h)?)
}
/// `-3:30` in seconds.
fn offset(t: &str) -> Option<i64> {
    let (sign, t) = match t.strip_prefix('-') { Some(t) => (-1, t), None => (1, t.strip_prefix('+').unwrap_or(t)) };
    let mut s = 0;
    for (k, p) in t.split(':').enumerate() {
        s += p.parse::<i64>().ok()? * [3600, 60, 1].get(k)?;
    }
    Some(sign * s)
}
/// `CET-1CEST,M3.5.0,M10.5.0/3`: letters, how far it is behind, the same of summer time, and when it begins and ends.
fn later(t: &str, from: i64, h: &mut History) -> Option<()> {
    fn word(t: &str) -> Option<(&str, &str)> {
        if let Some(r) = t.strip_prefix('<') { r.split_once('>') } else { Some(t.split_at(t.find(|c: char| !c.is_ascii_alphabetic()).unwrap_or(t.len()))) }
    }
    let (zone, dates) = t.split_once(',').unwrap_or((t, ""));
    let (letters, rest) = word(zone)?;
    let cut = rest.find(|c: char| !(c.is_ascii_digit() || matches!(c, '-' | '+' | ':'))).unwrap_or(rest.len());
    let ahead = -offset(&rest[..cut])?;
    if dates.is_empty() {
        return Some(());
    }
    let (summer, rest) = word(&rest[cut..])?;
    let (begin, end) = dates.split_once(',')?;
    // Ireland's summer time is its standard time by law, and winter is an hour behind. Here the later clock is the summer one
    let more = if rest.is_empty() { ahead + 3600 } else { -offset(rest)? };
    let mut kind = |ahead: i64, summer: bool, letters: &str| {
        let k = Kind { ahead, summer, letters: letters.into() };
        h.kinds.iter().position(|x| *x == k).unwrap_or_else(|| { h.kinds.push(k); h.kinds.len() - 1 })
    };
    let (a, b) = (kind(ahead, false, letters), kind(more, true, summer));
    for y in *YEARS.start()..=*YEARS.end() + 1 {
        let mut v = [(rule(begin, y)? - ahead, b), (rule(end, y)? - more, a)];
        v.sort();
        h.changes.extend(v.into_iter().filter(|c| c.0 > from));
    }
    Some(())
}
pub fn zones() -> &'static Zones {
    static T: OnceLock<Zones> = OnceLock::new();
    T.get_or_init(|| {
        let mut z = Zones { edition: "", histories: vec![], rows: vec![], places: HashMap::new() };
        let mut lands: HashMap<&str, Vec<usize>> = HashMap::new();
        let put = |z: &mut Zones, name: &str, rows: &[usize]| {
            let v = z.places.entry(fold(name).replace(['-', '_'], " ")).or_default();
            rows.iter().for_each(|r| if !v.contains(r) { v.push(*r) });
        };
        for l in TEXT.text().lines() {
            let f: Vec<&'static str> = l.split('\t').collect();
            match f[..] {
                ["#edition", e] => z.edition = e,
                ["=", rule, kinds, at] => {
                    let kinds = kinds.split(';').filter_map(|k| { let v: Vec<&str> = k.split(' ').collect(); Some(Kind { ahead: v[0].parse().ok()?, summer: v[1] == "1", letters: v[2].into() }) }).collect();
                    let start = number(2000, 1, 1) * DAY;
                    let changes = at.split(' ').filter(|c| c.len() > 1).filter_map(|c| Some((start + 60 * i64::from_str_radix(&c[..c.len() - 1], 36).ok()?, c[c.len() - 1..].parse().ok()?))).collect::<Vec<_>>();
                    let mut h = History { kinds, changes };
                    let from = h.changes.last().map_or(i64::MIN, |c| c.0);
                    later(rule, from, &mut h).expect("a rule of the table");
                    z.histories.push(h);
                }
                ["+", code, name] => {
                    if let Some(v) = lands.get(code) {
                        put(&mut z, name, v);
                        ALSO.iter().filter(|a| a.0 == code).for_each(|a| a.1.split('|').for_each(|n| put(&mut z, n, v)));
                    }
                }
                ["*", name, list] => {
                    let v: Vec<usize> = list.split(';').filter_map(|n| z.rows.iter().position(|r| r.name == n)).collect();
                    put(&mut z, name, &v);
                }
                [name, land, towns] if !name.starts_with('#') => {
                    let k = z.rows.len();
                    z.rows.push(Row { name, history: z.histories.len() - 1 });
                    lands.entry(land).or_default().push(k);
                    let own = name.rsplit('/').next().unwrap_or(name);
                    [name, own].into_iter().chain(towns.split(';').filter(|t| !t.is_empty())).for_each(|n| put(&mut z, n, &[k]));
                }
                _ => {}
            }
        }
        for (name, zone) in CALLED {
            let k = z.rows.iter().position(|r| r.name == *zone).expect("a zone of the table");
            name.split('|').for_each(|n| { z.places.insert(n.into(), vec![k]); });
        }
        z
    })
}
/// Other names of countries, by their code.
const ALSO: &[(&str, &str)] = &[("GB", "uk|britain|great britain|england|scotland|wales|northern ireland"), ("US", "usa|us|america"), ("AE", "uae|emirates"), ("NL", "holland|netherlands"), ("CZ", "czech republic"), ("KR", "korea"), ("CD", "congo"),
    ("CI", "cote d'ivoire"), ("MM", "burma"), ("TR", "turkiye"), ("VA", "vatican city"), ("CV", "cape verde"), ("TL", "east timor"), ("SZ", "swaziland"), ("MO", "macau")];
/// Names by which people call towns and times, and that the table does not have or would not be sure about.
const CALLED: &[(&str, &str)] = &[
    ("nyc|new york|washington dc|washington d.c.|eastern time|us eastern time|east coast", "America/New_York"), ("central time|us central time|dallas|houston", "America/Chicago"), ("mountain time|us mountain time", "America/Denver"),
    ("la|sf|pacific time|us pacific time|west coast|silicon valley|seattle", "America/Los_Angeles"), ("alaska", "America/Anchorage"), ("arizona", "America/Phoenix"), ("hawaii", "Pacific/Honolulu"), ("montreal|quebec city", "America/Toronto"),
    ("cologne|munich|frankfurt|nuremberg|hanover|central european time", "Europe/Berlin"), ("milan|naples|florence|venice|turin", "Europe/Rome"), ("seville|barcelona", "Europe/Madrid"), ("nice|lyon|marseille", "Europe/Paris"), ("geneva|basel|bern|lausanne", "Europe/Zurich"), ("kiev", "Europe/Kyiv"),
    ("cambridge|oxford", "Europe/London"), ("saint petersburg|st petersburg|st. petersburg", "Europe/Moscow"), ("salzburg|graz", "Europe/Vienna"), ("the hague|rotterdam", "Europe/Amsterdam"), ("porto", "Europe/Lisbon"), ("krakow|gdansk", "Europe/Warsaw"),
    ("bombay|calcutta|madras|bangalore|new delhi|delhi|goa", "Asia/Kolkata"), ("peking|beijing|xian", "Asia/Shanghai"), ("saigon|ho chi minh city|hanoi", "Asia/Ho_Chi_Minh"), ("rangoon", "Asia/Yangon"), ("bali", "Asia/Makassar"), ("tel aviv", "Asia/Jerusalem"), ("abu dhabi", "Asia/Dubai"),
    ("canberra", "Australia/Sydney"), ("rio|rio de janeiro|brasilia", "America/Sao_Paulo"), ("cape town|pretoria", "Africa/Johannesburg"), ("mexico city", "America/Mexico_City"), ("cancun", "America/Cancun"), ("wellington|christchurch", "Pacific/Auckland"),
];
/// Letters for a time that is the same everywhere and all year, in minutes ahead of universal time. Those with two meanings
/// are asked back.
const LETTERS: &[(&str, i64)] = &[("utc", 0), ("gmt", 0), ("z", 0), ("universal time", 0), ("greenwich mean time", 0), ("wet", 0), ("west", 60), ("cet", 60), ("cest", 120), ("mez", 60), ("mesz", 120), ("eet", 120), ("eest", 180), ("msk", 180), ("jst", 540), ("kst", 540), ("sgt", 480), ("hkt", 480), ("pkt", 300),
    ("est", -300), ("edt", -240), ("cdt", -300), ("mst", -420), ("mdt", -360), ("pst", -480), ("pdt", -420), ("akst", -540), ("akdt", -480), ("hst", -600), ("nst", -210), ("ndt", -150), ("adt", -180), ("aest", 600), ("aedt", 660), ("acst", 570), ("acdt", 630), ("awst", 480), ("nzst", 720), ("nzdt", 780), ("sast", 120), ("eat", 180), ("wat", 60)];
const TWICE: &[(&str, &str)] = &[("ist", "the time of India, of Israel or of Ireland"), ("cst", "the central time of the United States, or the time of China or of Cuba"), ("bst", "British summer time or the time of Bangladesh"), ("ast", "the Atlantic time of Canada or the time of Arabia"), ("gst", "the time of the Gulf or of South Georgia"), ("ect", "the time of Ecuador or of the Caribbean")];
/// `utc+2`, `gmt-5:30`, `utc +02:00`
fn fixed(low: &str) -> Option<Kind> {
    if let Some((n, m)) = LETTERS.iter().find(|l| l.0 == low) {
        return Some(Kind { ahead: m * 60, summer: false, letters: n.to_uppercase() });
    }
    let t = low.strip_prefix("utc").or_else(|| low.strip_prefix("gmt"))?.trim();
    let t = t.replace('\u{2212}', "-");
    let digits = t.trim_start_matches(['+', '-']);
    let digits = if digits.len() == 4 && !digits.contains(':') { format!("{}:{}", &digits[..2], digits.get(2..)?) } else { digits.into() };
    let s = offset(&digits).filter(|s| t.starts_with(['+', '-']) && *s <= 14 * 3600 && s % 900 == 0)?;
    Some(Kind { ahead: if t.starts_with('-') { -s } else { s }, summer: false, letters: low.to_uppercase().replace(' ', "") })
}
/// Could this be meant as a place? The table is not asked: that would unpack it for every question.
pub fn read(t: &str) -> Option<Expr> {
    let t = t.trim().trim_matches('"').trim();
    let low = t.to_lowercase();
    if fixed(&low).is_some() {
        return Some(Expr::str(t));
    }
    let word = |w: &str| w.starts_with(char::is_alphabetic) && w.chars().all(|c| c.is_alphabetic() || matches!(c, '\'' | '-' | '.' | '/' | '_' | ',')) && !matches!(w.to_lowercase().as_str(), "and" | "in" | "to" | "time" | "now" | "between" | "is" | "it" | "am" | "pm" | "at" | "from" | "on" | "of" | "noon" | "midnight" | "tomorrow" | "today" | "yesterday" | "when" | "if");
    (!t.is_empty() && !t.ends_with(',') && t.matches(',').count() < 2 && t.split_whitespace().count() < 5 && t.split_whitespace().all(word)).then(|| Expr::str(t))
}
fn shown(t: &str) -> String {
    t.split(' ').map(|w| match w.to_lowercase().as_str() { l @ ("of" | "the" | "and" | "de" | "la") if t.contains(' ') && !t.to_lowercase().starts_with(l) => l.into(), l if l.len() < 4 && !l.contains('.') && matches!(l, "nyc" | "la" | "sf" | "uk" | "usa" | "us" | "uae" | "dc") => l.to_uppercase(), _ => { let mut c = w.chars(); c.next().map_or(String::new(), |f| f.to_uppercase().chain(c).collect()) } }).collect::<Vec<_>>().join(" ")
}
/// The place that a name stands for, or a question back.
pub fn place(cx: &mut Cx, e: &Expr) -> R<Place> {
    cx.spend(2000)?;
    let t = e.as_str().unwrap_or("").trim();
    let low = fold(t).replace(['-', '_'], " ");
    let low = low.strip_suffix(" time").filter(|t| !matches!(*t, "eastern" | "central" | "mountain" | "pacific" | "universal" | "us eastern" | "us central" | "us mountain" | "us pacific" | "greenwich mean" | "central european")).unwrap_or(&low);
    if let Some(k) = fixed(&t.to_lowercase()).or_else(|| fixed(low)) {
        return Ok(Place { name: k.letters.clone(), zone: "", keeps: Keeps::Fixed(k) });
    }
    if let Some(m) = TWICE.iter().find(|x| x.0 == low) {
        return cx.refuse(No::Input, say!("{t} can be {m}. Write the name of a town instead", t = t.to_uppercase(), m = m.1));
    }
    let z = zones();
    let at = |n: &str| z.places.get(n.trim()).cloned().unwrap_or_default();
    let mut v = at(low);
    // "San José, Costa Rica"
    if let Some((a, b)) = low.split_once(',').filter(|_| v.is_empty()) {
        let there = at(b);
        v = at(a).into_iter().filter(|r| there.contains(r)).collect();
    }
    let Some(first) = v.first() else {
        return cx.refuse(No::Input, say!("I have no place called {t} in the table of times. Try the next large town, or a time such as UTC+2", t));
    };
    if v.iter().any(|r| z.rows[*r].history != z.rows[*first].history) {
        let mut names: Vec<&str> = vec![];
        let mut seen = vec![];
        v.iter().for_each(|r| if !seen.contains(&z.rows[*r].history) { seen.push(z.rows[*r].history); names.push(z.rows[*r].name) });
        let more = if names.len() > 6 { " and others" } else { "" };
        return cx.refuse(No::Input, say!("{t} has more than one time: {names}{more}. Write a town, or one of these names", t = shown(t), names = names[..names.len().min(6)].join(", "), more));
    }
    Ok(Place { name: shown(t), zone: z.rows[*first].name, keeps: Keeps::History(z.rows[*first].history) })
}
/// How a time on the clocks of a place is a moment.
pub enum Moment {
    Once(i64),
    /// The clocks were put forward over it. The moment of the change.
    Never(i64),
    /// They were put back: the first and the second time.
    Twice(i64, i64),
}
impl Place {
    /// What stands for it in a value: the name of the zone, or UTC+2.
    pub fn key(&self) -> &str {
        if self.zone.is_empty() { &self.name } else { self.zone }
    }
    /// The kind of time at a moment, in seconds since day 0 of universal time.
    pub fn kind(&self, t: i64) -> &Kind {
        match &self.keeps {
            Keeps::Fixed(k) => k,
            Keeps::History(h) => {
                let h = &zones().histories[*h];
                let k = h.changes.partition_point(|c| c.0 <= t);
                &h.kinds[if k == 0 { 0 } else { h.changes[k - 1].1 }]
            }
        }
    }
    pub fn local(&self, t: i64) -> i64 {
        t + self.kind(t).ahead
    }
    pub fn moment(&self, local: i64) -> Moment {
        let mut v: Vec<i64> = [-DAY, DAY].iter().map(|d| local - self.kind(local + d).ahead).filter(|t| self.local(*t) == local).collect();
        v.sort_unstable();
        v.dedup();
        match v[..] {
            [t] => Moment::Once(t),
            [a, b, ..] => Moment::Twice(a, b),
            [] => Moment::Never(self.changes(date(local.div_euclid(DAY))[0]).iter().map(|c| c.0).min_by_key(|t| (t + self.kind(t - 1).ahead - local).abs()).unwrap_or(local)),
        }
    }
    /// Moments of the year at which the clocks are put forward or back.
    pub fn changes(&self, y: i64) -> Vec<(i64, &Kind, &Kind)> {
        let Keeps::History(h) = &self.keeps else { return vec![] };
        let h = &zones().histories[*h];
        h.changes.iter().map(|c| c.0).filter(|t| date(self.local(t - 1).div_euclid(DAY))[0] == y).map(|t| (t, self.kind(t - 1), self.kind(t))).filter(|c| c.1.ahead != c.2.ahead).collect()
    }
}
/// `UTC+5:30`
pub fn ahead(s: i64) -> String {
    let (sign, s) = (if s < 0 { '-' } else { '+' }, s.abs());
    if s == 0 { "UTC".into() } else { format!("UTC{sign}{}{}", s / 3600, if s % 3600 == 0 { String::new() } else { format!(":{:02}", s / 60 % 60) }) }
}
/// The letters of a kind of time, if it has some: the table writes +04 where nobody uses any.
pub fn letters(k: &Kind) -> String {
    if k.letters.starts_with(['+', '-']) || k.letters.starts_with("UTC") { ahead(k.ahead) } else { format!("{}, {}", k.letters, ahead(k.ahead)) }
}
/// "7 h", "5 h 30 min"
pub fn length(s: i64) -> String {
    let v = [(s / 3600, "h"), (s / 60 % 60, "min"), (s % 60, "s")].iter().filter(|p| p.0 > 0).map(|p| format!("{} {}", p.0, p.1)).collect::<Vec<_>>();
    if v.is_empty() { "0 h".into() } else { v.join(" ") }
}
/// Names the table, and says what a time in the future rests on.
pub fn sourced(cx: &mut Cx, y: i64) -> R<()> {
    if !YEARS.contains(&y) {
        return cx.refuse(No::Unsupported, "The table of time zones here goes from the year 2000 to 2099");
    }
    let z = zones();
    for (name, claim, licence, valid) in [("IANA Time Zone Database", "when clocks are changed", "public domain", Some(format!("edition {}", z.edition))), ("GeoNames", "which zone a town is in", "CC BY 4.0", None)] {
        let mut s = Source::new(name, claim);
        (s.licence, s.valid, s.retrieved) = (licence.into(), valid, "2026-12-24".into());
        cx.source(Arc::new(s));
    }
    if y > z.edition.get(..4).and_then(|y| y.parse().ok()).unwrap_or(0) {
        cx.note(say!("Governments change these rules. This follows the table of edition {e}", e = z.edition));
    }
    Ok(())
}
