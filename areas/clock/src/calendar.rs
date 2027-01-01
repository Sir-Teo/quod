//! The same day in other calendars. All of them count from day 0, the first of January of the year 1. Reckoned calendars are
//! whole numbers after Dershowitz and Reingold, Calendrical Calculations; the Chinese one follows the Moon and the Sun.
use crate::day::{date, leap, number};
use std::f64::consts::PI;

// ---------- Jewish ----------
/// The first of Tishri.
pub fn hebrew_year(y: i64) -> i64 {
    // The day of the mean new moon, kept off Sunday, Wednesday and Friday
    let at = |y: i64| {
        let months = (235 * y - 234).div_euclid(19);
        let day = 29 * months + (12084 + 13753 * months).div_euclid(25920);
        day + ((3 * (day + 1)).rem_euclid(7) < 3) as i64
    };
    let (before, this, next) = (at(y - 1), at(y), at(y + 1));
    this - 1_373_428 + if next - this == 356 { 2 } else { (this - before == 382) as i64 }
}
/// The months of a year from Tishri on: their name and length.
fn hebrew_months(y: i64) -> Vec<(&'static str, i64)> {
    let days = hebrew_year(y + 1) - hebrew_year(y);
    let mut v = vec![("Tishri", 30), ("Heshvan", 29 + (days % 10 == 5) as i64), ("Kislev", 30 - (days % 10 == 3) as i64), ("Tevet", 29), ("Shevat", 30)];
    if days > 380 { v.extend([("Adar I", 30), ("Adar II", 29)]) } else { v.push(("Adar", 29)) }
    v.extend([("Nisan", 30), ("Iyar", 29), ("Sivan", 30), ("Tammuz", 29), ("Av", 30), ("Elul", 29)]);
    v
}
pub fn hebrew(n: i64) -> (i64, &'static str, i64) {
    let mut y = date(n)[0] + 3761;
    if hebrew_year(y) > n {
        y -= 1;
    }
    let mut left = n - hebrew_year(y);
    for (m, days) in hebrew_months(y) {
        if left < days {
            return (y, m, left + 1);
        }
        left -= days;
    }
    (y, "Elul", 29)
}
/// "Adar" is the second one in a year with two.
pub fn from_hebrew(y: i64, m: &str, d: i64) -> i64 {
    let v = hebrew_months(y);
    let k = v.iter().position(|x| x.0 == m).or_else(|| v.iter().position(|x| x.0 == "Adar II")).unwrap_or(0);
    hebrew_year(y) + v[..k].iter().map(|x| x.1).sum::<i64>() + d - 1
}

// ---------- Islamic, by its tables ----------
pub const ISLAMIC: [&str; 12] = ["Muharram", "Safar", "Rabi al-Awwal", "Rabi al-Thani", "Jumada al-Awwal", "Jumada al-Thani", "Rajab", "Shaban", "Ramadan", "Shawwal", "Dhu al-Qadah", "Dhu al-Hijjah"];
pub fn from_islamic(y: i64, m: i64, d: i64) -> i64 {
    227_013 + d + 29 * (m - 1) + (6 * m - 1).div_euclid(11) + (y - 1) * 354 + (3 + 11 * y).div_euclid(30)
}
pub fn islamic(n: i64) -> [i64; 3] {
    let y = (30 * (n - 227_014) + 10646).div_euclid(10631);
    let m = (11 * (n - from_islamic(y, 1, 1)) + 330).div_euclid(325);
    [y, m, n - from_islamic(y, m, 1) + 1]
}

// ---------- others by reckoning ----------
pub fn julian(n: i64) -> [i64; 3] {
    // Days since the first of March of the year 4801 before Christ
    let c = n + 1_721_426 + 32082;
    let y = (4 * c + 3).div_euclid(1461);
    let e = c - (1461 * y).div_euclid(4);
    let m = (5 * e + 2) / 153;
    [y - 4800 + m / 10, m + 3 - 12 * (m / 10), e - (153 * m + 2) / 5 + 1]
}
pub fn from_julian(y: i64, m: i64, d: i64) -> i64 {
    let a = (14 - m) / 12;
    let (y, m) = (y + 4800 - a, m + 12 * a - 3);
    d + (153 * m + 2) / 5 + 365 * y + y.div_euclid(4) - 32083 - 1_721_426
}
pub const PERSIAN: [&str; 12] = ["Farvardin", "Ordibehesht", "Khordad", "Tir", "Mordad", "Shahrivar", "Mehr", "Aban", "Azar", "Dey", "Bahman", "Esfand"];
/// Nowruz. The equinox before or after noon in Tehran decides. From 1304, when the calendar got its present form, to 1502 the
/// cycle of 33 years agrees with it; in 1503 the equinox comes a few minutes from noon.
pub fn persian_year(y: i64) -> i64 {
    let leaps = |y: i64| (1200..y).filter(|y| (25 * y + 11) % 33 < 8).count() as i64;
    number(2024, 3, 20) + (y - 1403) * 365 + leaps(y) - leaps(1403)
}
pub fn persian(n: i64) -> Option<[i64; 3]> {
    let y = date(n)[0] - 621;
    let y = y - (persian_year(y) > n) as i64;
    let k = n - persian_year(y);
    (1304..=1502).contains(&y).then(|| if k < 186 { [y, k / 31 + 1, k % 31 + 1] } else { [y, (k - 186) / 30 + 7, (k - 186) % 30 + 1] })
}
/// Years of 12 months of 30 days and 5 or 6 days, as the Copts and the Ethiopians count them, each from its own beginning.
pub fn coptic(n: i64, from: i64) -> [i64; 3] {
    let y = (4 * (n - from) + 1463).div_euclid(1461);
    let k = n - from - 365 * (y - 1) - y.div_euclid(4);
    [y, k / 30 + 1, k % 30 + 1]
}
pub const COPTIC: ([&str; 13], i64) = (["Thout", "Paopi", "Hathor", "Koiak", "Tobi", "Meshir", "Paremhat", "Parmouti", "Pashons", "Paoni", "Epip", "Mesori", "Pi Kogi Enavot"], 103_604);
pub const ETHIOPIAN: ([&str; 13], i64) = (["Meskerem", "Tekemt", "Hedar", "Tahsas", "Ter", "Yekatit", "Megabit", "Miazia", "Genbot", "Sene", "Hamle", "Nehase", "Pagumen"], 2795);
pub const SAKA: [&str; 12] = ["Chaitra", "Vaisakha", "Jyaishtha", "Ashadha", "Shravana", "Bhadra", "Ashvin", "Kartik", "Agrahayana", "Pausha", "Magha", "Phalguna"];
/// The national calendar of India, in use since 22 March 1957.
pub fn saka(n: i64) -> [i64; 3] {
    let begin = |y: i64| number(y, 3, 22 - leap(y) as i64);
    let y = date(n)[0];
    let y = y - (begin(y) > n) as i64;
    let (mut k, mut m) = (n - begin(y), 0);
    let days = |m: usize| if m == 0 { 30 + leap(y) as i64 } else { 30 + (m < 6) as i64 };
    while k >= days(m) {
        k -= days(m);
        m += 1;
    }
    [y - 78, m as i64 + 1, k + 1]
}
pub const FRENCH: [&str; 13] = ["Vendémiaire", "Brumaire", "Frimaire", "Nivôse", "Pluviôse", "Ventôse", "Germinal", "Floréal", "Prairial", "Messidor", "Thermidor", "Fructidor", "Sansculottides"];
/// As long as it was in force: from 22 September 1792 to the end of 1805. The years 3, 7 and 11 had a sixth extra day.
pub fn french(n: i64) -> Option<[i64; 3]> {
    let begin = |y: i64| number(1792, 9, 22) + (y - 1) * 365 + (y > 3) as i64 + (y > 7) as i64 + (y > 11) as i64;
    let y = (1..=14).rev().find(|y| begin(*y) <= n).filter(|_| n < number(1806, 1, 1))?;
    let k = n - begin(y);
    Some([y, k / 30 + 1, k % 30 + 1])
}
/// The long count, the day of the 260 and the day of the 365, by the usual correlation (584283).
pub fn maya(n: i64) -> Option<String> {
    const TZOLKIN: [&str; 20] = ["Imix", "Ik", "Akbal", "Kan", "Chicchan", "Cimi", "Manik", "Lamat", "Muluc", "Oc", "Chuen", "Eb", "Ben", "Ix", "Men", "Cib", "Caban", "Etznab", "Cauac", "Ahau"];
    const HAAB: [&str; 19] = ["Pop", "Uo", "Zip", "Zotz", "Tzec", "Xul", "Yaxkin", "Mol", "Chen", "Yax", "Zac", "Ceh", "Mac", "Kankin", "Muan", "Pax", "Kayab", "Cumku", "Uayeb"];
    let d = n + 1_721_426 - 584_283;
    let (count, haab) = ([d / 144_000, d / 7200 % 20, d / 360 % 20, d / 20 % 18, d % 20], (d + 348) % 365);
    Some(format!("{}, {} {}, {} {}", count.map(|x| x.to_string()).join("."), (d + 3) % 13 + 1, TZOLKIN[((d + 19) % 20) as usize], haab % 20, HAAB[(haab / 20) as usize]))
}

// ---------- Chinese ----------
/// Terrestrial time less universal time in days, after Espenak and Meeus.
fn delta(year: f64) -> f64 {
    let t = year - 2000.0;
    let s = match year {
        y if y < 1920.0 => { let t = y - 1900.0; -2.79 + 1.494119 * t - 0.0598939 * t * t + 0.0061966 * t.powi(3) - 0.000197 * t.powi(4) }
        y if y < 1941.0 => { let t = y - 1920.0; 21.2 + 0.84493 * t - 0.0761 * t * t + 0.0020936 * t.powi(3) }
        y if y < 1961.0 => { let t = y - 1950.0; 29.07 + 0.407 * t - t * t / 233.0 + t.powi(3) / 2547.0 }
        y if y < 1986.0 => { let t = y - 1975.0; 45.45 + 1.067 * t - t * t / 260.0 - t.powi(3) / 718.0 }
        y if y < 2005.0 => 63.86 + 0.3345 * t - 0.060374 * t * t + 0.0017275 * t.powi(3) + 0.000651814 * t.powi(4) + 0.00002373599 * t.powi(5),
        y if y < 2050.0 => 62.92 + 0.32217 * t + 0.005589 * t * t,
        y => -20.0 + 32.0 * ((y - 1820.0) / 100.0).powi(2) - 0.5628 * (2150.0 - y),
    };
    s / 86400.0
}
/// Days since day 0, in the time of China: Peking's own until 1928, eight hours ahead of universal time since.
fn in_china(tt: f64) -> f64 {
    let n = tt - 1_721_425.5;
    let y = 1.0 + n / 365.2425;
    n - delta(y) + if y < 1929.0 { 27_940.0 / 86400.0 } else { 1.0 / 3.0 }
}
/// The k-th new moon after that of 6 January 2000, in terrestrial time (Meeus, Astronomical Algorithms, chapter 49).
fn new_moon(k: f64) -> f64 {
    let t = k / 1236.85;
    let (rad, e) = (PI / 180.0, 1.0 - 0.002516 * t - 0.0000074 * t * t);
    let m = rad * (2.5534 + 29.1053567 * k - 0.0000014 * t * t);
    let l = rad * (201.5643 + 385.81693528 * k + 0.0107582 * t * t + 0.00001238 * t.powi(3));
    let f = rad * (160.7108 + 390.67050284 * k - 0.0016118 * t * t - 0.00000227 * t.powi(3));
    let o = rad * (124.7746 - 1.56375588 * k + 0.0020672 * t * t);
    let sum = -0.4072 * l.sin() + 0.17241 * e * m.sin() + 0.01608 * (2.0 * l).sin() + 0.01039 * (2.0 * f).sin() + 0.00739 * e * (l - m).sin() - 0.00514 * e * (l + m).sin()
        + 0.00208 * e * e * (2.0 * m).sin() - 0.00111 * (l - 2.0 * f).sin() - 0.00057 * (l + 2.0 * f).sin() + 0.00056 * e * (2.0 * l + m).sin() - 0.00042 * (3.0 * l).sin()
        + 0.00042 * e * (m + 2.0 * f).sin() + 0.00038 * e * (m - 2.0 * f).sin() - 0.00024 * e * (2.0 * l - m).sin() - 0.00017 * o.sin();
    2_451_550.09766 + 29.530588861 * k + 0.00015437 * t * t + sum + 0.000325 * (rad * (299.77 + 0.107408 * k - 0.009173 * t * t)).sin() + 0.000165 * (rad * (251.88 + 0.016321 * k)).sin()
}
/// Where the Sun stands on its yearly way, in degrees, at a moment in the time of China (Meeus, chapter 25).
fn sun(n: f64) -> f64 {
    let y = 1.0 + n / 365.2425;
    let t = (n - if y < 1929.0 { 27_940.0 / 86400.0 } else { 1.0 / 3.0 } + delta(y) + 1_721_425.5 - 2_451_545.0) / 36525.0;
    let rad = PI / 180.0;
    let m = rad * (357.52911 + 35999.05029 * t - 0.0001537 * t * t);
    let c = (1.914602 - 0.004817 * t) * m.sin() + (0.019993 - 0.000101 * t) * (2.0 * m).sin() + 0.000289 * (3.0 * m).sin();
    (280.46646 + 36000.76983 * t + 0.0003032 * t * t + c - 0.00569 - 0.00478 * (rad * (125.04 - 1934.136 * t)).sin()).rem_euclid(360.0)
}
/// The years that were compared with the published tables, see tests/clock.py.
pub const CHINESE: std::ops::RangeInclusive<i64> = 1901..=2099;
/// The months from the one with the winter solstice of the year before to that of this year: first day, number, leap?
fn chinese_months(y: i64) -> Vec<(i64, i64, bool)> {
    let start = |k: i64| in_china(new_moon(k as f64)).floor() as i64;
    // The new moon on or before the day of the solstice
    let eleventh = |y: i64| {
        let day = (number(y, 12, 20)..).find(|n| sun((n + 1) as f64) >= 270.0).unwrap_or(0);
        let k = ((day as f64 - number(2000, 1, 6) as f64) / 29.530588861).floor() as i64 + 1;
        (0..4).map(|j| k - j).find(|k| start(*k) <= day).unwrap_or(k)
    };
    let (a, b) = (eleventh(y - 1), eleventh(y));
    // In a year of 13 months the first in which the Sun reaches no multiple of 30 degrees counts twice
    let sign = |n: i64| (sun(n as f64) / 30.0).floor() as i64;
    let twice = (b - a == 13).then(|| (a + 1..b).find(|k| sign(start(*k)) == sign(start(k + 1)))).flatten();
    let mut number = 10;
    (a..=b).map(|k| { let leap = twice == Some(k); number += !leap as i64; (start(k), (number - 1) % 12 + 1, leap) }).collect()
}
pub fn chinese_year(y: i64) -> i64 {
    chinese_months(y).iter().find(|m| m.1 == 1).map_or(0, |m| m.0)
}
/// A day of a month of the Chinese year that begins in `y`, in the first of two months with one number.
pub fn from_chinese(y: i64, m: i64, d: i64) -> Option<i64> {
    let begin = chinese_year(y);
    let first = chinese_months(y).into_iter().chain(chinese_months(y + 1)).find(|x| x.0 >= begin && x.1 == m && !x.2)?;
    Some(first.0 + d - 1)
}
/// The day on which the Sun reaches 15 degrees, in the time of China.
pub fn qingming(y: i64) -> i64 {
    (number(y, 4, 2)..).find(|n| { let x = sun((n + 1) as f64); (15.0..180.0).contains(&x) }).unwrap_or(0)
}
/// The day of Diwali, and the one after it if the calendars of India do not agree. It is the day on whose evening the Moon is
/// new, in the first new Moon after the Sun has entered the Libra of the fixed stars, as seen from Delhi. If the new Moon
/// comes shortly after sunset, the calendars part ways; then only what the government has listed is given.
pub fn diwali(y: i64) -> Option<(i64, Option<i64>)> {
    const LISTED: [(i64, i64, i64); 3] = [(2013, 11, 3), (2024, 10, 31), (2025, 10, 20)];
    if !(2005..=2050).contains(&y) {
        return None;
    }
    if let Some(d) = LISTED.iter().find(|d| d.0 == y) {
        return Some((number(y, d.1, d.2), None));
    }
    // The fixed stars have moved away from the equinox by this angle (Lahiri)
    let libra = 180.0 + 23.853 + 0.013969 * (y - 2000) as f64;
    let enters = (0..6000).map(|h| number(y, 10, 1) as f64 + h as f64 / 100.0).find(|n| sun(*n) >= libra)?;
    let k = ((enters - number(2000, 1, 6) as f64) / 29.530588861).floor() - 1.0;
    // Delhi is two and a half hours behind China
    let t = (0..4).map(|j| in_china(new_moon(k + j as f64)) - 2.5 / 24.0).find(|t| *t + 2.5 / 24.0 >= enters)?;
    let (day, hour) = (t.floor() as i64, t.fract() * 24.0);
    Some(if hour < 17.3 { (day - 1, None) } else if hour > 18.9 { (day, None) } else { (day - 1, Some(day)) })
}
/// Year, month, whether it is the second of two, and day.
pub fn chinese(n: i64) -> Option<(i64, i64, bool, i64)> {
    let y = date(n)[0];
    if !CHINESE.contains(&y) {
        return None;
    }
    let y = y - (chinese_year(y) > n) as i64;
    let v: Vec<_> = chinese_months(y).into_iter().skip_while(|m| m.1 != 1).chain(chinese_months(y + 1)).collect();
    let m = v.iter().rev().find(|m| m.0 <= n)?;
    Some((y, m.1, m.2, n - m.0 + 1))
}
/// `fire goat`
pub fn animal(y: i64) -> (&'static str, &'static str) {
    const ELEMENTS: [&str; 5] = ["wood", "fire", "earth", "metal", "water"];
    const ANIMALS: [&str; 12] = ["rat", "ox", "tiger", "rabbit", "dragon", "snake", "horse", "goat", "monkey", "rooster", "dog", "pig"];
    (ELEMENTS[((y - 4).rem_euclid(10) / 2) as usize], ANIMALS[(y - 4).rem_euclid(12) as usize])
}
