//! Calendar arithmetic in the proleptic Gregorian calendar: today's rules, extended to every
//! year, including years before the calendar was adopted in 1582. Years run from 1 to 9999.
//!
//! Day numbers follow the era decomposition in Howard Hinnant's "chrono-compatible low-level
//! date algorithms"; Easter is the anonymous Gregorian computus (Meeus, Astronomical Algorithms, ch. 8).
use std::fmt;

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord, Debug, Hash)]
pub struct Date {
    y: i32,
    m: u8,
    d: u8,
}
pub const MONTHS: [&str; 12] = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"];
pub const WEEKDAYS: [&str; 7] = ["Monday", "Tuesday", "Wednesday", "Thursday", "Friday", "Saturday", "Sunday"];

pub fn is_leap(y: i32) -> bool {
    y % 4 == 0 && (y % 100 != 0 || y % 400 == 0)
}
pub fn days_in_month(y: i32, m: u8) -> u8 {
    match m {
        2 => 28 + is_leap(y) as u8,
        4 | 6 | 9 | 11 => 30,
        _ => 31,
    }
}
/// Leap years in 1..=y.
fn leaps(y: i32) -> i32 {
    y / 4 - y / 100 + y / 400
}
pub fn leap_years_between(a: i32, b: i32) -> i32 {
    if a > b { 0 } else { leaps(b) - leaps(a - 1) }
}
impl Date {
    pub fn new(y: i32, m: u8, d: u8) -> Result<Date, String> {
        if !(1..=9999).contains(&y) {
            return Err(format!("I handle years 1 to 9999, and {y} is outside that range"));
        }
        if !(1..=12).contains(&m) {
            return Err(format!("There is no month number {m}"));
        }
        if d == 0 || d > days_in_month(y, m) {
            return Err(format!("{} {y} has {} days, so there is no {} {d}", MONTHS[m as usize - 1], days_in_month(y, m), MONTHS[m as usize - 1]));
        }
        Ok(Date { y, m, d })
    }
    /// For dates the program knows to be real.
    pub(crate) fn at(y: i32, m: u8, d: u8) -> Date {
        Date { y, m, d }
    }
    pub fn year(self) -> i32 {
        self.y
    }
    pub fn month(self) -> u8 {
        self.m
    }
    pub fn day(self) -> u8 {
        self.d
    }
    /// Parses `2024-03-05`.
    pub fn parse_iso(s: &str) -> Result<Date, String> {
        let v: Vec<&str> = s.trim().split('-').collect();
        let bad = || format!("“{s}” is not a date of the form 2024-03-05");
        let [y, m, d] = v[..] else { return Err(bad()) };
        Date::new(y.parse().map_err(|_| bad())?, m.parse().map_err(|_| bad())?, d.parse().map_err(|_| bad())?)
    }
    /// Days since 0001-01-01, which is day 0 and a Monday.
    pub fn number(self) -> i64 {
        // Years start in March so that the leap day comes last
        let y = self.y as i64 - (self.m <= 2) as i64;
        let (era, yoe) = (y.div_euclid(400), y.rem_euclid(400));
        let doy = (153 * ((self.m as i64 + 9) % 12) + 2) / 5 + self.d as i64 - 1;
        era * 146_097 + yoe * 365 + yoe / 4 - yoe / 100 + doy - 306
    }
    pub fn from_number(n: i64) -> Result<Date, String> {
        let z = n + 306;
        let (era, doe) = (z.div_euclid(146_097), z.rem_euclid(146_097));
        let yoe = (doe - doe / 1460 + doe / 36524 - doe / 146_096) / 365;
        let doy = doe - (365 * yoe + yoe / 4 - yoe / 100);
        let mp = (5 * doy + 2) / 153;
        let (d, m) = (doy - (153 * mp + 2) / 5 + 1, if mp < 10 { mp + 3 } else { mp - 9 });
        let y = yoe + era * 400 + (m <= 2) as i64;
        if !(1..=9999).contains(&y) {
            return Err("That lands outside the years 1 to 9999, which is as far as I go".into());
        }
        Ok(Date { y: y as i32, m: m as u8, d: d as u8 })
    }
    pub fn add_days(self, n: i64) -> Result<Date, String> {
        Date::from_number(self.number().checked_add(n).filter(|v| v.abs() < 1 << 40).unwrap_or(-1 << 40))
    }
    /// Same day number in another month; true when the day had to be moved back to the month's end.
    pub fn add_months(self, n: i64) -> Result<(Date, bool), String> {
        let k = (self.y as i64 * 12 + self.m as i64 - 1).checked_add(n).filter(|v| (12..120_000).contains(v)).ok_or("That lands outside the years 1 to 9999, which is as far as I go")?;
        let (y, m) = ((k / 12) as i32, (k % 12) as u8 + 1);
        let d = self.d.min(days_in_month(y, m));
        Ok((Date { y, m, d }, d != self.d))
    }
    /// 0 for Monday to 6 for Sunday.
    pub fn weekday(self) -> usize {
        self.number().rem_euclid(7) as usize
    }
    pub fn weekday_name(self) -> &'static str {
        WEEKDAYS[self.weekday()]
    }
    pub fn day_of_year(self) -> i64 {
        self.number() - Date::at(self.y, 1, 1).number() + 1
    }
    /// ISO 8601 week-numbering year and week: weeks start on Monday, week 1 contains the first Thursday.
    pub fn iso_week(self) -> (i32, i64) {
        let thursday = self.number() - self.weekday() as i64 + 3;
        // The Thursday can fall in year 0 or 10000; only its year and day of year are needed
        let y = if thursday < Date::at(self.y, 1, 1).number() { self.y - 1 } else if thursday > Date::at(self.y, 12, 31).number() { self.y + 1 } else { self.y };
        let jan1 = if y == self.y { Date::at(y, 1, 1).number() } else if y < self.y { Date::at(self.y, 1, 1).number() - 365 - is_leap(y) as i64 } else { Date::at(self.y, 12, 31).number() + 1 };
        (y, (thursday - jan1) / 7 + 1)
    }
    pub fn iso(self) -> String {
        format!("{:04}-{:02}-{:02}", self.y, self.m, self.d)
    }
    /// `Tuesday, 5 March 2024`
    pub fn long(self) -> String {
        format!("{}, {self}", self.weekday_name())
    }
    /// The n-th given weekday of a month; n = -1 for the last one.
    pub fn nth_weekday(y: i32, m: u8, wd: usize, n: i64) -> Option<Date> {
        let d = if n > 0 {
            let first = Date::new(y, m, 1).ok()?.weekday();
            1 + (wd + 7 - first) as i64 % 7 + 7 * (n - 1)
        } else {
            let z = Date::new(y, m, days_in_month(y, m)).ok()?;
            z.d as i64 - (z.weekday() + 7 - wd) as i64 % 7
        };
        Date::new(y, m, u8::try_from(d).ok()?).ok()
    }
    /// Full years, months and days from `self` to a later date.
    pub fn until(self, o: Date) -> (i64, i64, i64) {
        let mut k = (o.y as i64 - self.y as i64) * 12 + o.m as i64 - self.m as i64;
        let at = |k| self.add_months(k).map_or(self, |p| p.0);
        if at(k) > o {
            k -= 1;
        }
        (k / 12, k % 12, o.number() - at(k).number())
    }
    /// The Julian-calendar date for the same day (used in much of Europe before 1582).
    pub fn julian(self) -> (i32, u8, u8) {
        // Julian day number, then the inverse of the Julian day count
        let jdn = self.number() + 1_721_426;
        let c = jdn + 32082;
        let d = (4 * c + 3) / 1461;
        let e = c - 1461 * d / 4;
        let m = (5 * e + 2) / 153;
        ((d - 4800 + m / 10) as i32, (m + 3 - 12 * (m / 10)) as u8, (e - (153 * m + 2) / 5 + 1) as u8)
    }
    /// The Gregorian date of a day named in the Julian calendar.
    pub fn from_julian(y: i32, m: u8, d: u8) -> Result<Date, String> {
        let a = (14 - m as i64) / 12;
        let (yy, mm) = (y as i64 + 4800 - a, m as i64 + 12 * a - 3);
        let jdn = d as i64 + (153 * mm + 2) / 5 + 365 * yy + yy / 4 - 32083;
        Date::from_number(jdn - 1_721_426)
    }
}
impl fmt::Display for Date {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{} {} {}", self.d, MONTHS[self.m as usize - 1], self.y)
    }
}
/// Monday-to-Friday days in the half-open range from `a` to `b`.
pub fn weekdays_between(a: Date, b: Date) -> i64 {
    let f = |n: i64| n.div_euclid(7) * 5 + n.rem_euclid(7).min(5); // weekdays before day n
    f(b.number()) - f(a.number())
}
/// Moves by weekdays, skipping Saturdays and Sundays.
pub fn add_weekdays(d: Date, n: i64) -> Result<Date, String> {
    if n.abs() > 3_000_000 {
        return Err("That lands outside the years 1 to 9999, which is as far as I go".into());
    }
    let step = n.signum();
    let mut x = d.add_days(n / 5 * 7)?;
    let mut left = n % 5;
    if n != 0 && left == 0 && x.weekday() > 4 {
        // Landing on a weekend after whole weeks: the count ended on the previous weekday
        while x.weekday() > 4 {
            x = x.add_days(-step)?;
        }
    }
    while left != 0 {
        x = x.add_days(step)?;
        if x.weekday() < 5 {
            left -= step;
        }
    }
    Ok(x)
}
/// Easter Sunday in the Western churches.
pub fn easter(y: i32) -> Date {
    let (a, b, c) = (y % 19, y / 100, y % 100);
    let h = (19 * a + b - b / 4 - (b - (b + 8) / 25 + 1) / 3 + 15) % 30;
    let l = (32 + 2 * (b % 4) + 2 * (c / 4) - h - c % 4) % 7;
    let m = (a + 11 * h + 22 * l) / 451;
    let k = h + l - 7 * m + 114;
    Date::at(y, (k / 31) as u8, (k % 31 + 1) as u8)
}
/// Easter Sunday in most Orthodox churches, as a Gregorian date.
pub fn orthodox_easter(y: i32) -> Date {
    let (a, b, c) = (y % 4, y % 7, y % 19);
    let d = (19 * c + 15) % 30;
    let e = (2 * a + 4 * b - d + 34) % 7;
    let k = d + e + 114;
    Date::from_julian(y, (k / 31) as u8, (k % 31 + 1) as u8).unwrap_or_else(|_| easter(y))
}

pub struct Holiday {
    pub name: &'static str,
    /// Which country or church this rule follows, when that matters
    pub rule: &'static str,
    pub date: Option<Date>,
}
/// Days whose date follows from the Gregorian calendar alone.
pub fn holiday(name: &str, y: i32) -> Option<Holiday> {
    let fixed = |name, m, d| Some(Holiday { name, rule: "", date: Date::new(y, m, d).ok() });
    let nth = |name, rule, m, wd, n| Some(Holiday { name, rule, date: Date::nth_weekday(y, m, wd, n) });
    let e = |name, k: i64| Some(Holiday { name, rule: "Western churches", date: easter(y).add_days(k).ok() });
    match name {
        "new years day" | "new years" | "new year" => fixed("New Year's Day", 1, 1),
        "new years eve" => fixed("New Year's Eve", 12, 31),
        "christmas" | "christmas day" | "xmas" => fixed("Christmas Day", 12, 25),
        "christmas eve" | "xmas eve" => fixed("Christmas Eve", 12, 24),
        "boxing day" => fixed("Boxing Day", 12, 26),
        "halloween" => fixed("Halloween", 10, 31),
        "valentines day" | "valentines" | "valentine day" => fixed("Valentine's Day", 2, 14),
        "st patricks day" | "saint patricks day" => fixed("St Patrick's Day", 3, 17),
        "april fools day" | "april fools" => fixed("April Fools' Day", 4, 1),
        "groundhog day" => fixed("Groundhog Day", 2, 2),
        "pi day" => fixed("Pi Day", 3, 14),
        "star wars day" => fixed("Star Wars Day", 5, 4),
        "earth day" => fixed("Earth Day", 4, 22),
        "cinco de mayo" => fixed("Cinco de Mayo", 5, 5),
        "juneteenth" => fixed("Juneteenth", 6, 19),
        "canada day" => fixed("Canada Day", 7, 1),
        "independence day" | "fourth of july" => Some(Holiday { name: "Independence Day", rule: "United States", date: Date::new(y, 7, 4).ok() }),
        "bastille day" => fixed("Bastille Day", 7, 14),
        "bonfire night" | "guy fawkes night" => fixed("Bonfire Night", 11, 5),
        "veterans day" => fixed("Veterans Day", 11, 11),
        "remembrance day" => fixed("Remembrance Day", 11, 11),
        "australia day" => fixed("Australia Day", 1, 26),
        "leap day" => Some(Holiday { name: "Leap Day", rule: "", date: Date::new(y, 2, 29).ok() }),
        "mlk day" | "martin luther king day" => nth("Martin Luther King Day", "United States", 1, 0, 3),
        "presidents day" => nth("Presidents' Day", "United States", 2, 0, 3),
        "mothers day" => nth("Mother's Day", "United States and most countries; the United Kingdom and some others differ", 5, 6, 2),
        "fathers day" => nth("Father's Day", "United States, United Kingdom and many others; some countries differ", 6, 6, 3),
        "memorial day" => nth("Memorial Day", "United States", 5, 0, -1),
        "labor day" => nth("Labor Day", "United States and Canada; many countries use 1 May", 9, 0, 1),
        "columbus day" => nth("Columbus Day", "United States", 10, 0, 2),
        "canadian thanksgiving" => nth("Thanksgiving", "Canada", 10, 0, 2),
        "thanksgiving" | "thanksgiving day" => nth("Thanksgiving", "United States; Canada uses the second Monday of October", 11, 3, 4),
        "black friday" => Some(Holiday { name: "Black Friday", rule: "the day after Thanksgiving in the United States", date: Date::nth_weekday(y, 11, 3, 4).and_then(|d| d.add_days(1).ok()) }),
        "easter" | "easter sunday" => e("Easter Sunday", 0),
        "good friday" => e("Good Friday", -2),
        "easter monday" => e("Easter Monday", 1),
        "ash wednesday" => e("Ash Wednesday", -46),
        "palm sunday" => e("Palm Sunday", -7),
        "pentecost" => e("Pentecost", 49),
        "orthodox easter" => Some(Holiday { name: "Orthodox Easter", rule: "most Orthodox churches", date: Some(orthodox_easter(y)) }),
        _ => None,
    }
}
/// Every name [`holiday`] knows, longest first so that phrases match greedily.
pub const HOLIDAYS: &[&str] = &[
    "martin luther king day", "canadian thanksgiving", "saint patricks day", "guy fawkes night", "independence day", "thanksgiving day", "remembrance day", "april fools day", "st patricks day", "orthodox easter",
    "fourth of july", "valentines day", "presidents day", "valentine day", "bonfire night", "easter sunday", "easter monday", "christmas eve", "christmas day", "new years eve", "ash wednesday", "groundhog day",
    "cinco de mayo", "new years day", "star wars day", "australia day", "bastille day", "columbus day", "memorial day", "veterans day", "thanksgiving", "black friday", "mothers day", "fathers day", "april fools",
    "good friday", "palm sunday", "canada day", "boxing day", "juneteenth", "valentines", "earth day", "halloween", "labor day", "pentecost", "christmas", "new years", "xmas eve", "new year", "leap day", "mlk day", "pi day",
    "easter", "xmas",
];
/// Days set by the Moon or by local announcement; no table is built in, so they are refused by name.
pub const MOON_DAYS: &[&str] = &["ramadan", "eid", "diwali", "hanukkah", "chanukah", "passover", "yom kippur", "rosh hashanah", "chinese new year", "lunar new year", "vesak", "holi", "nowruz", "purim"];

#[cfg(test)]
mod tests {
    use super::*;
    fn d(s: &str) -> Date {
        Date::parse_iso(s).unwrap()
    }
    #[test]
    fn every_day_round_trips() {
        // Walk the whole range by the school rules and compare with the formulas
        let (mut y, mut m, mut dd) = (1, 1u8, 1u8);
        for n in 0..3_652_059i64 {
            let x = Date::from_number(n).unwrap();
            assert!(x == Date::at(y, m, dd) && x.number() == n);
            dd += 1;
            if dd > days_in_month(y, m) {
                dd = 1;
                m += 1;
                if m > 12 {
                    m = 1;
                    y += 1;
                }
            }
        }
        assert!(Date::from_number(3_652_059).is_err() && Date::from_number(-1).is_err());
    }
    #[test]
    fn known_days() {
        assert_eq!(d("1776-07-04").weekday_name(), "Thursday");
        assert_eq!(d("2000-01-01").weekday_name(), "Saturday");
        assert_eq!(d("1969-07-20").weekday_name(), "Sunday");
        for (s, y, w) in [("2024-12-30", 2025, 1), ("2021-01-03", 2020, 53), ("2026-12-31", 2026, 53), ("2005-01-01", 2004, 53), ("2008-12-29", 2009, 1), ("0001-01-01", 1, 1), ("9999-12-31", 9999, 52)] {
            assert_eq!(d(s).iso_week(), (y, w), "{s}");
        }
        for (y, s) in [(2024, "2024-03-31"), (2025, "2025-04-20"), (2038, "2038-04-25"), (1961, "1961-04-02"), (2285, "2285-03-22")] {
            assert_eq!(easter(y), d(s));
        }
        for (y, s) in [(2024, "2024-05-05"), (2025, "2025-04-20"), (2026, "2026-04-12"), (2027, "2027-05-02")] {
            assert_eq!(orthodox_easter(y), d(s));
        }
        assert_eq!(d("1582-10-15").julian(), (1582, 10, 5));
        assert_eq!(Date::from_julian(1066, 10, 14).unwrap(), d("1066-10-20"));
        assert_eq!(holiday("thanksgiving", 2026).unwrap().date, Some(d("2026-11-26")));
        assert_eq!(holiday("memorial day", 2027).unwrap().date, Some(d("2027-05-31")));
        assert!(holiday("leap day", 2027).unwrap().date.is_none());
        for h in HOLIDAYS {
            assert!(holiday(h, 2028).unwrap().date.is_some(), "{h}");
        }
        assert!(HOLIDAYS.windows(2).all(|w| w[0].len() >= w[1].len()));
    }
    #[test]
    fn arithmetic() {
        assert_eq!(d("2024-01-31").add_months(1).unwrap(), (d("2024-02-29"), true));
        assert_eq!(d("2024-03-31").add_months(-13).unwrap(), (d("2023-02-28"), true));
        assert_eq!(d("2000-02-29").until(d("2023-02-28")), (23, 0, 0));
        assert_eq!(d("1990-05-12").until(d("2026-12-23")), (36, 7, 11));
        assert_eq!(leap_years_between(2000, 2024), 7);
        assert_eq!(leap_years_between(1900, 1903), 0);
        assert_eq!(weekdays_between(d("2024-03-01"), d("2024-04-01")), 21);
        // Brute force the weekday counters from every starting weekday
        for s in 0..14 {
            let a = d("2024-03-01").add_days(s).unwrap();
            for n in 0..40 {
                let b = a.add_days(n).unwrap();
                let slow = (0..n).filter(|&k| a.add_days(k).unwrap().weekday() < 5).count() as i64;
                assert_eq!(weekdays_between(a, b), slow);
            }
            for n in [-13i64, -10, -5, -4, -1, 1, 4, 5, 6, 10, 13] {
                let (mut x, mut left) = (a, n.abs());
                while left > 0 {
                    x = x.add_days(n.signum()).unwrap();
                    left -= (x.weekday() < 5) as i64;
                }
                assert_eq!(add_weekdays(a, n).unwrap(), x, "{a} {n}");
            }
        }
        assert!(Date::new(2023, 2, 29).unwrap_err().contains("28 days"));
        assert!(Date::new(1900, 2, 29).is_err() && Date::new(2000, 2, 29).is_ok());
        assert!(d("9999-12-31").add_days(1).is_err() && d("2024-01-01").add_days(i64::MAX).is_err());
    }
}
