//! Days that follow a rule: holidays by name, and the public holidays of some countries by their laws.
//!
//! A rule is `12-25`, `e-2` (two days before Easter), `o+0` (after the Easter of the eastern churches), `11/thu/4` (the fourth
//! Thursday of November, -1 for the last), `6/sat>20` (the first Saturday from the 20th on), `5/mon<24` (the last one up to
//! it), `h Kislev 25`, `i 9 1` (month and day of the Islamic tables), `c` (the Chinese year), `c 8 15` (a day of its eighth month), `q` (the
//! Sun at 15 degrees), `k 1` and `k 2` (the Coptic and the Ethiopian year), `s` (that of India), `j` (1 January of the Julian calendar), `p` (the Persian one), `d` (Diwali), or
//! `=07-10 06-25` for days that a law names from 2023 on.
//! Behind it stands what happens on a weekend: `~` the nearest working day, `+` the Monday after it, `*` two days later.
use crate::calendar;
use crate::day::{date, days, number, weekday};
use quod_expr::Expr;

/// Easter Sunday of the western churches (Meeus, Astronomical Algorithms, chapter 8).
pub fn easter(y: i64) -> i64 {
    let (a, b, c) = (y % 19, y / 100, y % 100);
    let h = (19 * a + b - b / 4 - (b - (b + 8) / 25 + 1) / 3 + 15) % 30;
    let l = (32 + 2 * (b % 4) + 2 * (c / 4) - h - c % 4) % 7;
    let k = h + l - 7 * ((a + 11 * h + 22 * l) / 451) + 114;
    number(y, k / 31, k % 31 + 1)
}
/// That of most eastern churches, which reckon by the Julian calendar.
pub fn orthodox(y: i64) -> i64 {
    let d = (19 * (y % 19) + 15) % 30;
    let k = d + (2 * (y % 4) + 4 * (y % 7) - d + 34) % 7 + 114;
    calendar::from_julian(y, k / 31, k % 31 + 1)
}
pub fn nth(y: i64, m: i64, w: i64, k: i64) -> i64 {
    if k > 0 { from(number(y, m, 1), w) + 7 * (k - 1) } else { from(number(y, m, days(y, m)) - 6, w) }
}
/// The first such weekday from a day on.
pub fn from(n: i64, w: i64) -> i64 {
    n + (w - weekday(n)).rem_euclid(7)
}
/// The days of a year that a rule names: two for an Islamic feast in some years.
fn at(rule: &str, y: i64) -> Vec<i64> {
    let int = |t: &str| t.parse::<i64>().unwrap_or(0);
    let week = |t: &str| ["mon", "tue", "wed", "thu", "fri", "sat", "sun"].iter().position(|w| *w == t).unwrap_or(0) as i64;
    let r = rule.trim_end_matches(['~', '+', '*']);
    let own = |n: i64| if date(n)[0] == y { vec![n] } else { vec![] };
    match r.as_bytes()[0] {
        b'e' => vec![easter(y) + int(&r[1..])],
        b'o' => vec![orthodox(y) + int(&r[1..])],
        b'c' if r.len() > 1 => {
            let (m, d) = r[2..].split_once(' ').unwrap_or(("", ""));
            if calendar::CHINESE.contains(&y) && y < 2099 { calendar::from_chinese(y, int(m), int(d)).into_iter().collect() } else { vec![] }
        }
        b'c' => if calendar::CHINESE.contains(&y) { vec![calendar::chinese_year(y)] } else { vec![] },
        b'q' => if calendar::CHINESE.contains(&y) { vec![calendar::qingming(y)] } else { vec![] },
        b'k' => { let from = if int(&r[2..]) == 1 { calendar::COPTIC.1 } else { calendar::ETHIOPIAN.1 }; (1..=12000).contains(&y).then(|| number(y, 9, 1)).and_then(|a| (a..a + 200).find(|n| calendar::coptic(*n, from)[1..] == [1, 1])).filter(|n| date(*n)[0] == y).into_iter().collect() }
        b's' => if y >= 1957 { vec![number(y, 3, 22 - crate::day::leap(y) as i64)] } else { vec![] },
        b'j' => vec![calendar::from_julian(y, 1, 1)],
        b'p' => if (1800..2254).contains(&y) { vec![calendar::persian_year(y - 621)] } else { vec![] },
        b'd' => calendar::diwali(y).filter(|d| d.1.is_none()).map(|d| d.0).into_iter().collect(),
        b'h' => {
            let (m, d) = r[2..].split_once(' ').unwrap_or(("", ""));
            [y + 3760, y + 3761].iter().flat_map(|h| own(calendar::from_hebrew(*h, m, int(d)))).collect()
        }
        b'i' => {
            let (m, d) = r[2..].split_once(' ').unwrap_or(("", ""));
            let h = calendar::islamic(number(y, 1, 1))[0];
            // The 31st of a month is its last day, the one before the next month
            let (m, d, back) = if d == "31" { (int(m) + 1, 1, 1) } else { (int(m), int(d), 0) };
            (h..h + 3).flat_map(|h| own(calendar::from_islamic(h, m, d) - back)).collect()
        }
        b'=' => r[1..].split(' ').nth((y - 2023).max(-1) as usize).and_then(|t| t.split_once('-')).map(|(m, d)| number(y, int(m), int(d))).into_iter().collect(),
        _ => {
            if let Some((m, d)) = r.split_once('-').filter(|_| !r.contains('/')) {
                let (m, d) = (int(m), int(d));
                return if d <= days(y, m) { vec![number(y, m, d)] } else { vec![] };
            }
            let (m, rest) = r.split_once('/').unwrap_or(("1", "mon/1"));
            let (w, k) = (week(&rest[..3]), int(&rest[4..]));
            vec![match rest.as_bytes()[3] { b'>' => from(number(y, int(m), k), w), b'<' => from(number(y, int(m), k) - 6, w), _ => nth(y, int(m), w, k) }]
        }
    }
}
/// The day off that belongs to the feast.
fn off(rule: &str, n: i64) -> i64 {
    match (rule.as_bytes()[rule.len() - 1], weekday(n)) { (b'~', 5) => n - 1, (b'~' | b'+', 6) => n + 1, (b'+' | b'*', 5) | (b'*', 6) => n + 2, _ => n }
}

// ---------- by name ----------
/// What people call it, how it is written, its rule, and what else to say.
pub struct Feast(pub &'static str, pub &'static str, pub &'static str, pub Told);
#[derive(Clone, Copy, PartialEq)]
pub enum Told {
    Plain,
    /// It begins on the evening before.
    Evening,
    /// By the tables; the Moon has to be seen.
    Moon,
    Usa,
    Britain,
    /// Whatever else belongs to this one.
    Also(&'static str),
}
use Told::*;
/// From when on a rule holds, for those that people ask about in the years before it, and days that were moved once.
const SINCE: &[(&str, i64)] = &[
    ("Martin Luther King Day", 1986), ("Presidents' Day", 1971), ("Memorial Day", 1971), ("Columbus Day", 1971), ("Veterans Day", 1978), ("Labor Day", 1894), ("Thanksgiving", 1942), ("Black Friday", 1942), ("Cyber Monday", 2005), ("Giving Tuesday", 2012),
    ("Thanksgiving in Canada", 1957), ("Mother's Day", 1914), ("Father's Day", 1972), ("Early May bank holiday", 1978), ("Spring bank holiday", 1971), ("Summer bank holiday", 1971), ("Election Day", 1875), ("Diwali", 2005),
];
const MOVED: &[(&str, i64, i64, i64)] = &[("Early May bank holiday", 1995, 5, 8), ("Early May bank holiday", 2020, 5, 8), ("Spring bank holiday", 2002, 6, 4), ("Spring bank holiday", 2012, 6, 4), ("Spring bank holiday", 2022, 6, 2)];
pub const FEASTS: &[Feast] = &[
    Feast("new years day|new year|new years|new year's day|new year's", "New Year's Day", "1-1", Plain),
    Feast("new years eve|new year's eve|silvester", "New Year's Eve", "12-31", Plain),
    Feast("epiphany|three kings day", "Epiphany", "1-6", Plain),
    Feast("groundhog day", "Groundhog Day", "2-2", Plain),
    Feast("valentines day|valentine's day|valentines", "Valentine's Day", "2-14", Plain),
    Feast("leap day", "Leap Day", "2-29", Plain),
    Feast("pi day", "Pi Day", "3-14", Plain),
    Feast("st patricks day|st patrick's day|saint patrick's day|st. patrick's day", "St Patrick's Day", "3-17", Plain),
    Feast("april fools day|april fools' day|april fool's day|april fools", "April Fools' Day", "4-1", Plain),
    Feast("earth day", "Earth Day", "4-22", Plain),
    Feast("may day", "May Day", "5-1", Plain),
    Feast("labour day|labour day in europe|international workers' day|workers' day|international labour day", "Labour Day", "5-1", Also("In most countries. The United States and Canada keep it on the first Monday of September, New Zealand on the fourth Monday of October, and every state of Australia on a day of its own")),
    Feast("star wars day", "Star Wars Day", "5-4", Plain),
    Feast("canada day", "Canada Day", "7-1", Plain),
    Feast("independence day|fourth of july|4th of july", "Independence Day", "7-4", Usa),
    Feast("bastille day", "Bastille Day", "7-14", Plain),
    Feast("halloween", "Halloween", "10-31", Plain),
    Feast("all saints day|all saints' day", "All Saints' Day", "11-1", Plain),
    Feast("bonfire night|guy fawkes night", "Bonfire Night", "11-5", Plain),
    Feast("st nicholas day|saint nicholas day", "St Nicholas Day", "12-6", Plain),
    Feast("christmas eve", "Christmas Eve", "12-24", Plain),
    Feast("christmas|christmas day|xmas", "Christmas Day", "12-25", Plain),
    Feast("boxing day", "Boxing Day", "12-26", Plain),
    Feast("juneteenth", "Juneteenth", "6-19", Plain),
    Feast("veterans day", "Veterans Day", "11-11", Usa),
    Feast("remembrance day|armistice day", "Remembrance Day", "11-11", Also("In Britain the ceremonies are on Remembrance Sunday, the second Sunday of November")),
    Feast("martin luther king day|mlk day", "Martin Luther King Day", "1/mon/3", Usa),
    Feast("presidents day|presidents' day", "Presidents' Day", "2/mon/3", Usa),
    Feast("memorial day", "Memorial Day", "5/mon/-1", Usa),
    Feast("labor day", "Labor Day", "9/mon/1", Usa),
    Feast("columbus day", "Columbus Day", "10/mon/2", Usa),
    Feast("thanksgiving|thanksgiving day", "Thanksgiving", "11/thu/4", Usa),
    Feast("canadian thanksgiving|thanksgiving in canada", "Thanksgiving in Canada", "10/mon/2", Plain),
    Feast("black friday", "Black Friday", "11/fri>23", Usa),
    Feast("mothers day|mother's day", "Mother's Day", "5/sun/2", Also("In the United States and most countries. In Britain and Ireland Mother's Day is Mothering Sunday, three weeks before Easter, and some countries have another day")),
    Feast("mothering sunday|uk mothers day|uk mother's day", "Mothering Sunday", "e-21", Britain),
    Feast("fathers day|father's day", "Father's Day", "6/sun/3", Also("In the United States, Britain and most countries. In Spain, Italy and Portugal it is 19 March, in Germany Ascension Day, and in Australia the first Sunday of September")),
    Feast("early may bank holiday", "Early May bank holiday", "5/mon/1", Britain),
    Feast("spring bank holiday", "Spring bank holiday", "5/mon/-1", Britain),
    Feast("august bank holiday|summer bank holiday", "Summer bank holiday", "8/mon/-1", Britain),
    Feast("shrove tuesday|pancake day|mardi gras", "Shrove Tuesday", "e-47", Plain),
    Feast("ash wednesday|lent", "Ash Wednesday", "e-46", Plain),
    Feast("palm sunday", "Palm Sunday", "e-7", Plain),
    Feast("maundy thursday", "Maundy Thursday", "e-3", Plain),
    Feast("good friday", "Good Friday", "e-2", Plain),
    Feast("easter|easter sunday", "Easter Sunday", "e+0", Plain),
    Feast("easter monday", "Easter Monday", "e+1", Plain),
    Feast("ascension day|ascension", "Ascension Day", "e+39", Plain),
    Feast("pentecost|whit sunday|whitsun", "Pentecost", "e+49", Plain),
    Feast("whit monday|pentecost monday", "Whit Monday", "e+50", Plain),
    Feast("corpus christi", "Corpus Christi", "e+60", Plain),
    Feast("orthodox easter", "Orthodox Easter", "o+0", Also("That of Finland keeps the western day")),
    Feast("orthodox christmas", "Orthodox Christmas", "1-7", Also("In Russia, Serbia, Georgia and wherever a church keeps the Julian calendar. Greece, Romania and Bulgaria keep 25 December, and most of Ukraine too since 2023")),
    Feast("purim", "Purim", "h Adar 14", Evening),
    Feast("passover|pesach", "Passover", "h Nisan 15", Evening),
    Feast("shavuot", "Shavuot", "h Sivan 6", Evening),
    Feast("rosh hashanah|rosh hashana|rosh ha-shanah|jewish new year|hebrew new year|new year of the jews", "Rosh Hashanah", "h Tishri 1", Evening),
    Feast("yom kippur", "Yom Kippur", "h Tishri 10", Evening),
    Feast("sukkot", "Sukkot", "h Tishri 15", Evening),
    Feast("hanukkah|chanukah|hanukah", "Hanukkah", "h Kislev 25", Evening),
    Feast("ramadan|first day of ramadan|start of ramadan|beginning of ramadan", "the first day of Ramadan", "i 9 1", Moon),
    Feast("eid|eid al-fitr|eid al fitr|eid ul fitr|end of ramadan", "Eid al-Fitr", "i 10 1", Moon),
    Feast("ramadan end|last day of ramadan|last day of fasting", "the last day of Ramadan", "i 9 31", Moon),
    Feast("eid al-adha|eid al adha|eid ul adha", "Eid al-Adha", "i 12 10", Moon),
    Feast("islamic new year|muslim new year|hijri new year|arabic new year|muharram", "the Islamic new year", "i 1 1", Moon),
    Feast("ashura", "Ashura", "i 1 10", Moon),
    Feast("mawlid|birthday of the prophet", "Mawlid", "i 3 12", Moon),
    Feast("chinese new year|lunar new year|spring festival", "the Chinese new year", "c", Plain),
    Feast("nowruz|norouz|persian new year|iranian new year", "Nowruz", "p", Plain),
    Feast("ethiopian new year|enkutatash", "the Ethiopian new year", "k 2", Plain),
    Feast("coptic new year|nayrouz|feast of nayrouz", "the Coptic new year", "k 1", Plain),
    Feast("indian new year|indian national new year|saka new year", "the new year of the Indian national calendar", "s", Also("The first day of Chaitra in the calendar of the state. Many peoples of India begin their year on other days: Ugadi and Gudi Padwa go by the Moon, and Vaisakhi and Puthandu are about 14 April")),
    Feast("thai new year|songkran", "Songkran", "4-13", Also("The feast goes on to 15 April. The year of the Thai calendar is counted from 1 January since 1941")),
    Feast("julian new year|old new year|orthodox new year", "the new year of the Julian calendar", "j", Also("The first of January of the Julian calendar, as it is kept in Russia and Serbia")),
    Feast("lantern festival", "the Lantern Festival", "c 1 15", Plain),
    Feast("qingming|qingming festival|tomb sweeping day|tomb-sweeping day", "Qingming", "q", Plain),
    Feast("dragon boat festival", "the Dragon Boat Festival", "c 5 5", Plain),
    Feast("qixi|qixi festival", "Qixi", "c 7 7", Plain),
    Feast("mid-autumn festival|mid autumn festival|moon festival|mooncake festival", "the Mid-Autumn Festival", "c 8 15", Plain),
    Feast("double ninth festival|chongyang festival", "the Double Ninth Festival", "c 9 9", Plain),
    Feast("tu bishvat|tu b'shevat|tu bshvat", "Tu BiShvat", "h Shevat 15", Evening),
    Feast("lag baomer|lag b'omer|lag bomer", "Lag BaOmer", "h Iyar 18", Evening),
    Feast("shemini atzeret", "Shemini Atzeret", "h Tishri 22", Evening),
    Feast("simchat torah", "Simchat Torah", "h Tishri 23", Also("It begins on the evening before. In Israel it is one day earlier, together with Shemini Atzeret")),
    Feast("diwali|deepavali|divali", "Diwali", "d", Also("Worked out from the new Moon as seen from Delhi: the main day, that of Lakshmi. Parts of the south, such as Tamil Nadu, keep it a day earlier, and Singapore and other countries announce a day of their own")),
    Feast("cyber monday", "Cyber Monday", "11/mon>26", Usa),
    Feast("giving tuesday", "Giving Tuesday", "11/tue>27", Plain),
    Feast("election day|us election day", "Election Day", "11/tue>2", Also("In the United States. Congress is elected in even years, and the president in every fourth")),
    Feast("indigenous peoples' day|indigenous peoples day", "Indigenous Peoples' Day", "10/mon/2", Usa),
    Feast("flag day", "Flag Day", "6-14", Usa),
    Feast("cinco de mayo", "Cinco de Mayo", "5-5", Plain),
    Feast("kwanzaa", "the first day of Kwanzaa", "12-26", Plain),
    Feast("australia day", "Australia Day", "1-26", Plain),
    Feast("anzac day", "Anzac Day", "4-25", Plain),
    Feast("waitangi day", "Waitangi Day", "2-6", Plain),
    Feast("victoria day", "Victoria Day", "5/mon<24", Also("In Canada")),
    Feast("german unity day|day of german unity", "German Unity Day", "10-3", Plain),
    Feast("burns night", "Burns Night", "1-25", Plain),
    Feast("st davids day|st david's day|saint david's day", "St David's Day", "3-1", Plain),
    Feast("st georges day|st george's day|saint george's day", "St George's Day", "4-23", Plain),
    Feast("st andrews day|st andrew's day|saint andrew's day", "St Andrew's Day", "11-30", Plain),
    Feast("st stephens day|st stephen's day|second day of christmas", "St Stephen's Day", "12-26", Plain),
    Feast("international women's day|international womens day|women's day|womens day", "International Women's Day", "3-8", Plain),
    Feast("walpurgis night", "Walpurgis Night", "4-30", Plain),
    Feast("candlemas", "Candlemas", "2-2", Plain),
    Feast("all souls day|all souls' day|day of the dead", "All Souls' Day", "11-2", Plain),
    Feast("st lucys day|st lucy's day|saint lucy's day", "St Lucy's Day", "12-13", Plain),
    Feast("rose monday", "Rose Monday", "e-48", Plain),
    Feast("holy saturday|easter saturday", "Holy Saturday", "e-1", Plain),
    Feast("trinity sunday", "Trinity Sunday", "e+56", Plain),
];
/// Days that are left to local calendars and announcements: no date is given here.
pub const LOCAL: &[&str] = &["holi", "vesak", "navratri", "dussehra", "raksha bandhan", "ganesh chaturthi"];
/// `christmas`, `the ramadan`: also one of which there is no table, to say so.
pub fn read(t: &str) -> Option<Expr> {
    let t = quod_area::fold(t.trim()).replace('\u{2019}', "'");
    let t = t.strip_prefix("the ").unwrap_or(&t);
    (find(t).is_some() || LOCAL.contains(&t)).then(|| Expr::str(t))
}
pub fn is_feast(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| read(t).is_some())
}
pub fn find(name: &str) -> Option<&'static Feast> {
    let name = quod_area::fold(name).replace('\u{2019}', "'");
    let name = name.strip_prefix("the ").unwrap_or(&name);
    FEASTS.iter().find(|f| f.0.split('|').any(|n| n == name))
}
impl Feast {
    /// The first year in which its rule holds.
    pub fn since(&self) -> i64 {
        SINCE.iter().find(|s| s.0 == self.1).map_or(i64::MIN, |s| s.1)
    }
    pub fn days(&self, y: i64) -> Vec<i64> {
        if y < self.since() {
            return vec![];
        }
        if let Some(m) = MOVED.iter().find(|m| m.0 == self.1 && m.1 == y) {
            return vec![number(y, m.2, m.3)];
        }
        at(self.2, y).into_iter().filter(|n| *n >= 0).collect()
    }
}
/// For reading "christmas 2026" as a day; not for a feast that the Moon has to show, or that comes twice in the year.
pub fn named(name: &str, y: i64) -> Option<i64> {
    find(name).filter(|f| f.3 != Moon).and_then(|f| match f.days(y)[..] { [n] => Some(n), _ => None })
}

// ---------- by country ----------
/// The first year for which the lists were compared with others, and the last for which they are offered.
pub const YEARS: std::ops::RangeInclusive<i64> = 2023..=2050;
pub struct Land {
    pub code: &'static str,
    /// As in "the public holidays of"
    pub name: &'static str,
    pub names: &'static str,
    pub law: &'static str,
    /// Name, rule, and from when until when.
    pub days: &'static [(&'static str, &'static str, i64, i64)],
    /// What the list leaves out.
    pub but: &'static str,
}
const E: i64 = 9999;
pub const LANDS: &[Land] = &[
    Land { code: "US", name: "the United States", names: "united states|usa|us|america|united states of america", law: "5 U.S.C. 6103", but: "These are the holidays of the federal government; states and employers have their own.", days: &[
        ("New Year's Day", "1-1~", 0, E), ("Birthday of Martin Luther King, Jr.", "1/mon/3", 0, E), ("Washington's Birthday", "2/mon/3", 0, E), ("Memorial Day", "5/mon/-1", 0, E), ("Juneteenth", "6-19~", 0, E), ("Independence Day", "7-4~", 0, E),
        ("Labor Day", "9/mon/1", 0, E), ("Columbus Day", "10/mon/2", 0, E), ("Veterans Day", "11-11~", 0, E), ("Thanksgiving Day", "11/thu/4", 0, E), ("Christmas Day", "12-25~", 0, E)] },
    Land { code: "GB", name: "England and Wales", names: "united kingdom|uk|great britain|britain|england|wales|england and wales", law: "Banking and Financial Dealings Act 1971", but: "This is the list of England and Wales; Scotland and Northern Ireland have others.", days: &[
        ("New Year's Day", "1-1+", 0, E), ("Good Friday", "e-2", 0, E), ("Easter Monday", "e+1", 0, E), ("Early May bank holiday", "5/mon/1", 0, E), ("Coronation of King Charles III", "5-8", 2023, 2023), ("Spring bank holiday", "5/mon/-1", 0, E),
        ("Summer bank holiday", "8/mon/-1", 0, E), ("Christmas Day", "12-25*", 0, E), ("Boxing Day", "12-26*", 0, E)] },
    Land { code: "IE", name: "Ireland", names: "ireland|republic of ireland", law: "Organisation of Working Time Act 1997", but: "A holiday on a weekend is made up for by another day, which the employer names.", days: &[
        ("New Year's Day", "1-1", 0, E), ("St Brigid's Day", "brigid", 0, E), ("St Patrick's Day", "3-17", 0, E), ("Easter Monday", "e+1", 0, E), ("May Day", "5/mon/1", 0, E), ("June holiday", "6/mon/1", 0, E), ("August holiday", "8/mon/1", 0, E),
        ("October holiday", "10/mon/-1", 0, E), ("Christmas Day", "12-25", 0, E), ("St Stephen's Day", "12-26", 0, E)] },
    Land { code: "CA", name: "Canada", names: "canada", law: "Canada Labour Code, section 166", but: "These are the holidays of the federal law; provinces have their own, and a holiday on a weekend is given on another day.", days: &[
        ("New Year's Day", "1-1", 0, E), ("Good Friday", "e-2", 0, E), ("Victoria Day", "5/mon<24", 0, E), ("Canada Day", "7-1", 0, E), ("Labour Day", "9/mon/1", 0, E), ("National Day for Truth and Reconciliation", "9-30", 0, E), ("Thanksgiving Day", "10/mon/2", 0, E),
        ("Remembrance Day", "11-11", 0, E), ("Christmas Day", "12-25", 0, E), ("Boxing Day", "12-26", 0, E)] },
    Land { code: "NZ", name: "New Zealand", names: "new zealand", law: "Holidays Act 2003 and Te Kahui o Matariki Public Holiday Act 2022", but: "Every region has an anniversary day besides.", days: &[
        ("New Year's Day", "1-1*", 0, E), ("Day after New Year's Day", "1-2*", 0, E), ("Waitangi Day", "2-6+", 0, E), ("Good Friday", "e-2", 0, E), ("Easter Monday", "e+1", 0, E), ("Anzac Day", "4-25+", 0, E), ("King's Birthday", "6/mon/1", 0, E),
        ("Matariki", "=07-14 06-28 06-20 07-10 06-25 07-14 07-06 06-21 07-11 07-02 06-24 07-07 06-29 07-18 07-10 06-25 07-15 07-06 07-19 07-11 07-03 06-24 07-07 06-29 07-19 07-03 06-25 07-15", 0, E), ("Labour Day", "10/mon/4", 0, E), ("Christmas Day", "12-25*", 0, E), ("Boxing Day", "12-26*", 0, E)] },
    Land { code: "DE", name: "Germany", names: "germany|deutschland", law: "the holiday laws of the sixteen states", but: "These nine are holidays in all of Germany; every state has some more.", days: &[
        ("New Year's Day", "1-1", 0, E), ("Good Friday", "e-2", 0, E), ("Easter Monday", "e+1", 0, E), ("Labour Day", "5-1", 0, E), ("Ascension Day", "e+39", 0, E), ("Whit Monday", "e+50", 0, E), ("German Unity Day", "10-3", 0, E), ("Christmas Day", "12-25", 0, E), ("Second Day of Christmas", "12-26", 0, E)] },
    Land { code: "AT", name: "Austria", names: "austria", law: "Arbeitsruhegesetz, section 7", but: "", days: &[
        ("New Year's Day", "1-1", 0, E), ("Epiphany", "1-6", 0, E), ("Easter Monday", "e+1", 0, E), ("Labour Day", "5-1", 0, E), ("Ascension Day", "e+39", 0, E), ("Whit Monday", "e+50", 0, E), ("Corpus Christi", "e+60", 0, E), ("Assumption Day", "8-15", 0, E),
        ("National Day", "10-26", 0, E), ("All Saints' Day", "11-1", 0, E), ("Immaculate Conception", "12-8", 0, E), ("Christmas Day", "12-25", 0, E), ("St Stephen's Day", "12-26", 0, E)] },
    Land { code: "FR", name: "France", names: "france", law: "Code du travail, L3133-1", but: "Alsace and Moselle have two more, and overseas regions have their own.", days: &[
        ("New Year's Day", "1-1", 0, E), ("Easter Monday", "e+1", 0, E), ("Labour Day", "5-1", 0, E), ("Victory Day", "5-8", 0, E), ("Ascension Day", "e+39", 0, E), ("Whit Monday", "e+50", 0, E), ("Bastille Day", "7-14", 0, E), ("Assumption Day", "8-15", 0, E),
        ("All Saints' Day", "11-1", 0, E), ("Armistice Day", "11-11", 0, E), ("Christmas Day", "12-25", 0, E)] },
    Land { code: "BE", name: "Belgium", names: "belgium", law: "Royal Decree of 18 April 1974", but: "A holiday on a weekend is given on another day.", days: &[
        ("New Year's Day", "1-1", 0, E), ("Easter Monday", "e+1", 0, E), ("Labour Day", "5-1", 0, E), ("Ascension Day", "e+39", 0, E), ("Whit Monday", "e+50", 0, E), ("National Day", "7-21", 0, E), ("Assumption Day", "8-15", 0, E), ("All Saints' Day", "11-1", 0, E),
        ("Armistice Day", "11-11", 0, E), ("Christmas Day", "12-25", 0, E)] },
    Land { code: "ES", name: "Spain", names: "spain", law: "Estatuto de los Trabajadores, article 37.2, and Royal Decree 2001/1983", but: "These are the days that all of Spain keeps; every region and town has some more.", days: &[
        ("New Year's Day", "1-1", 0, E), ("Epiphany", "1-6", 0, E), ("Good Friday", "e-2", 0, E), ("Labour Day", "5-1", 0, E), ("Assumption Day", "8-15", 0, E), ("National Day", "10-12", 0, E), ("All Saints' Day", "11-1", 0, E), ("Constitution Day", "12-6", 0, E),
        ("Immaculate Conception", "12-8", 0, E), ("Christmas Day", "12-25", 0, E)] },
    Land { code: "PL", name: "Poland", names: "poland", law: "Act of 18 January 1951 on days free from work", but: "", days: &[
        ("New Year's Day", "1-1", 0, E), ("Epiphany", "1-6", 0, E), ("Easter Sunday", "e+0", 0, E), ("Easter Monday", "e+1", 0, E), ("Labour Day", "5-1", 0, E), ("Constitution Day", "5-3", 0, E), ("Pentecost", "e+49", 0, E), ("Corpus Christi", "e+60", 0, E),
        ("Assumption Day", "8-15", 0, E), ("All Saints' Day", "11-1", 0, E), ("Independence Day", "11-11", 0, E), ("Christmas Eve", "12-24", 2025, E), ("Christmas Day", "12-25", 0, E), ("Second Day of Christmas", "12-26", 0, E)] },
    Land { code: "NO", name: "Norway", names: "norway", law: "Acts of 24 February 1995 and of 26 April 1947", but: "", days: &[
        ("New Year's Day", "1-1", 0, E), ("Maundy Thursday", "e-3", 0, E), ("Good Friday", "e-2", 0, E), ("Easter Sunday", "e+0", 0, E), ("Easter Monday", "e+1", 0, E), ("Labour Day", "5-1", 0, E), ("Constitution Day", "5-17", 0, E), ("Ascension Day", "e+39", 0, E),
        ("Pentecost", "e+49", 0, E), ("Whit Monday", "e+50", 0, E), ("Christmas Day", "12-25", 0, E), ("Second Day of Christmas", "12-26", 0, E)] },
    Land { code: "SE", name: "Sweden", names: "sweden", law: "Act 1989:253 on public holidays", but: "Midsummer Eve, Christmas Eve and New Year's Eve are free for most people, but not by this law.", days: &[
        ("New Year's Day", "1-1", 0, E), ("Epiphany", "1-6", 0, E), ("Good Friday", "e-2", 0, E), ("Easter Sunday", "e+0", 0, E), ("Easter Monday", "e+1", 0, E), ("Labour Day", "5-1", 0, E), ("Ascension Day", "e+39", 0, E), ("Pentecost", "e+49", 0, E),
        ("National Day", "6-6", 0, E), ("Midsummer Day", "6/sat>20", 0, E), ("All Saints' Day", "10/sat>31", 0, E), ("Christmas Day", "12-25", 0, E), ("Second Day of Christmas", "12-26", 0, E)] },
    Land { code: "DK", name: "Denmark", names: "denmark", law: "Order 270 of 2023 under Act 214 of 2023, and the older church laws", but: "Constitution Day and Christmas Eve are free for many people, but not by this law.", days: &[
        ("New Year's Day", "1-1", 0, E), ("Maundy Thursday", "e-3", 0, E), ("Good Friday", "e-2", 0, E), ("Easter Sunday", "e+0", 0, E), ("Easter Monday", "e+1", 0, E), ("Great Prayer Day", "e+26", 0, 2023), ("Ascension Day", "e+39", 0, E), ("Pentecost", "e+49", 0, E),
        ("Whit Monday", "e+50", 0, E), ("Christmas Day", "12-25", 0, E), ("Second Day of Christmas", "12-26", 0, E)] },
    Land { code: "PT", name: "Portugal", names: "portugal", law: "C\u{f3}digo do Trabalho, article 234", but: "Every town has a day of its own besides.", days: &[
        ("New Year's Day", "1-1", 0, E), ("Good Friday", "e-2", 0, E), ("Easter Sunday", "e+0", 0, E), ("Freedom Day", "4-25", 0, E), ("Labour Day", "5-1", 0, E), ("Corpus Christi", "e+60", 0, E), ("Portugal Day", "6-10", 0, E), ("Assumption Day", "8-15", 0, E),
        ("Republic Day", "10-5", 0, E), ("All Saints' Day", "11-1", 0, E), ("Restoration of Independence", "12-1", 0, E), ("Immaculate Conception", "12-8", 0, E), ("Christmas Day", "12-25", 0, E)] },
    Land { code: "IN", name: "India", names: "india", law: "the notifications of the central government", but: "These three days are kept in all of India; the other holidays differ from state to state and follow several calendars.", days: &[
        ("Republic Day", "1-26", 0, E), ("Independence Day", "8-15", 0, E), ("Gandhi Jayanti", "10-2", 0, E)] },
];
pub fn land(name: &str) -> Option<&'static Land> {
    let name = quod_area::fold(name);
    let name = name.strip_prefix("the ").unwrap_or(&name);
    LANDS.iter().find(|l| l.code.eq_ignore_ascii_case(name) || l.names.split('|').any(|n| n == name))
}
impl Land {
    /// Name, the day itself, and the day off, in their order.
    pub fn year(&self, y: i64) -> Vec<(&'static str, i64, i64)> {
        let one = |y: i64, (name, rule, from, to): &(&'static str, &'static str, i64, i64)| {
            // The first Monday of February, or the first of February if that is a Friday
            let n = if *rule == "brigid" { vec![if weekday(number(y, 2, 1)) == 4 { number(y, 2, 1) } else { nth(y, 2, 0, 1) }] } else { at(rule, y) };
            let n = if (*from..=*to).contains(&y) { n } else { vec![] };
            n.into_iter().map(|n| (*name, n, off(rule, n))).collect::<Vec<_>>()
        };
        // The first of January on a Saturday is made up for on the last day of the year before
        let mut v: Vec<_> = (y..=y + 1).flat_map(|z| self.days.iter().flat_map(move |d| one(z, d))).filter(|d| date(d.1)[0] == y || date(d.2)[0] == y).collect();
        v.sort_by_key(|d| d.1);
        v
    }
}
