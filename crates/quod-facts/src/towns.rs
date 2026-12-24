//! Towns that the table of large cities does not have, the state a town lies in and the zone whose time it keeps. The table
//! is made by scripts/facts/towns.py and is read only when a question needs it: line by line, because nobody asks twice.

use crate::data::City;
use crate::names::{country, norm, other_name, place};

/// The browser fetches this table after the page is there (scripts/build-web.sh), so nothing else may be done here.
#[inline(never)]
fn table() -> &'static str {
    include_str!("../data/towns.txt")
}

fn towns() -> impl Iterator<Item = City> {
    let mut head = ("", "", "");
    table().lines().filter(|l| !l.starts_with('#')).filter_map(move |l| {
        let f: Vec<&'static str> = l.split(['\t', ' ']).collect();
        if let Some(l) = l.strip_prefix('=') {
            let f: Vec<&'static str> = l.split('\t').collect();
            head = (f[0], f[1], f[2]);
            return None;
        }
        let name = l.split('\t').next()?;
        let [lat, lon, people] = f[f.len() - 3..] else { return None };
        let population = people.trim_end_matches('*');
        Some(City { name, ascii: "", country: head.1, population, lat, lon, capital: population != people, updated: "", part: head.2, zone: head.0 })
    })
}

/// How a name of the table fits what was typed, which is normalised: whole, or as its beginning, as Las Palmas de Gran Canaria.
fn fits(name: &str, typed: &str) -> Option<bool> {
    let whole = |n: &str| match n.strip_prefix(typed)? {
        "" | " city" => Some(true),
        rest => rest.starts_with(' ').then_some(false),
    };
    // Most names need no normalising, and there are forty thousand
    if name.bytes().all(|b| b.is_ascii_alphabetic() || b == b' ') && !name.starts_with("The ") && !name.contains("St") {
        return if name.len() < typed.len() || !name.as_bytes()[..typed.len()].eq_ignore_ascii_case(typed.as_bytes()) { None } else { whole(&name.to_ascii_lowercase()) };
    }
    whole(&norm(name))
}

/// The country, the state or its letters.
fn lies_in(c: &City, region: &str, land: Option<&str>) -> bool {
    land == Some(c.country) || c.part.split(';').any(|p| !p.is_empty() && norm(p) == region)
}

/// Towns of a name, the largest first: "Aspen", "Springfield, Illinois", "paris france". Beginnings of names count where
/// nothing has the whole name. Also, whether it was said where the town is.
pub(crate) fn find(s: &str) -> Result<(Vec<City>, bool), String> {
    let all = |typed: &str, region: Option<&str>| -> Result<Vec<City>, String> {
        let typed = norm(typed);
        if typed.len() < 2 {
            return Ok(vec![]);
        }
        let region = region.map(norm);
        // "Georgia" is a country and a state, "Virgin Islands" two countries
        let land = region.as_deref().and_then(|r| country(r).ok().flatten()).map(|c| c.iso2);
        let also = other_name(&typed);
        let (mut whole, mut begun) = (vec![], vec![]);
        for c in towns().filter(|c| region.as_deref().is_none_or(|r| lies_in(c, r, land))) {
            match fits(c.name, &typed).or_else(|| fits(c.name, also?).filter(|w| *w)) {
                Some(true) => whole.push(c),
                Some(false) if typed.len() > 3 => begun.push(c),
                _ => {}
            }
        }
        let mut v = if whole.is_empty() { begun } else { whole };
        v.sort_by_key(|c| std::cmp::Reverse(c.people()));
        Ok(v)
    };
    if let Some((a, b)) = s.split_once(',') {
        return Ok((all(a, Some(b))?, true));
    }
    let v = all(s, None)?;
    let w: Vec<&str> = s.split_whitespace().collect();
    if v.iter().any(|c| fits(c.name, &norm(s)) == Some(true)) {
        return Ok((v, false));
    }
    for k in (1..w.len()).rev() {
        let split = all(&w[..k].join(" "), Some(&w[k..].join(" ")))?;
        if !split.is_empty() {
            return Ok((split, true));
        }
    }
    Ok((v, false))
}

/// "Portland, Oregon, United States": the state where many towns share a name, and Quod's name for the country.
pub(crate) fn full(c: &City) -> String {
    match c.part.split(';').next() {
        Some(p) if !p.is_empty() && c.country != "GB" => place(c).replacen(',', &format!(", {p},"), 1),
        _ => place(c),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_table_is_whole() {
        let mut n = 0;
        for c in towns() {
            n += 1;
            let ok = c.people() > 0 && c.lat.parse::<f64>().is_ok_and(|x| x.abs() <= 90.0) && c.lon.parse::<f64>().is_ok_and(|x| x.abs() <= 180.0);
            assert!(ok && c.zone.contains('/') && c.country.len() == 2 && !c.name.is_empty(), "{c:?}");
        }
        assert!(n > 40_000, "{n}");
    }

    #[test]
    fn a_name_is_found_as_it_is_typed() {
        for (typed, name, zone) in [
            ("Chamonix", "Chamonix-Mont-Blanc", "Europe/Paris"), ("las palmas", "Las Palmas de Gran Canaria", "Atlantic/Canary"), ("portland oregon", "Portland", "America/Los_Angeles"), ("Portland, ME", "Portland", "America/New_York"),
            ("tromso", "Tromsø", "Europe/Oslo"), ("the hague", "The Hague", "Europe/Amsterdam"), ("bruges", "Brugge", "Europe/Brussels"), ("London, Canada", "London", "America/Toronto"), ("london england", "London", "Europe/London"),
            ("st moritz", "St. Moritz", "Europe/Zurich"), ("athens, georgia", "Athens", "America/New_York"), ("new york", "New York City", "America/New_York"),
        ] {
            let v = find(typed).unwrap().0;
            assert!(v.first().is_some_and(|c| c.name == name && c.zone == zone), "{typed}: {v:?}");
        }
        assert!(find("Paris, Oregon").unwrap().0.is_empty());
    }
}
