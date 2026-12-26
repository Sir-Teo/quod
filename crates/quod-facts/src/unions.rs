//! Who is in the European Union, the euro area and the Schengen area, and since when.
use crate::answer::{receipt, FactAnswer, Status, Table};
use crate::data::Country;
use crate::names::{country, country_name};

/// Country, and the years in which it joined the Union, the euro area and the Schengen area; 0 where it did not.
const MEMBERS: &[(&str, [u16; 3])] = &[
    ("AT", [1995, 1999, 1997]), ("BE", [1958, 1999, 1995]), ("BG", [2007, 2026, 2024]), ("HR", [2013, 2023, 2023]), ("CY", [2004, 2008, 0]), ("CZ", [2004, 0, 2007]), ("DK", [1973, 0, 2001]), ("EE", [2004, 2011, 2007]), ("FI", [1995, 1999, 2001]),
    ("FR", [1958, 1999, 1995]), ("DE", [1958, 1999, 1995]), ("GR", [1981, 2001, 2000]), ("HU", [2004, 0, 2007]), ("IE", [1973, 1999, 0]), ("IT", [1958, 1999, 1997]), ("LV", [2004, 2014, 2007]), ("LT", [2004, 2015, 2007]), ("LU", [1958, 1999, 1995]),
    ("MT", [2004, 2008, 2007]), ("NL", [1958, 1999, 1995]), ("PL", [2004, 0, 2007]), ("PT", [1986, 1999, 1995]), ("RO", [2007, 0, 2024]), ("SK", [2004, 2009, 2007]), ("SI", [2004, 2007, 2007]), ("ES", [1986, 1999, 1995]), ("SE", [1995, 0, 2001]),
];
/// As they are said in an answer, and as people call them.
const UNIONS: [(&str, &[&str]); 3] = [
    ("the European Union", &["the european union", "european union", "the eu", "eu", "the e u"]),
    ("the euro area", &["the euro area", "euro area", "the eurozone", "eurozone", "the euro zone", "euro zone", "the euro", "euro"]),
    ("the Schengen area", &["the schengen area", "schengen area", "the schengen zone", "schengen zone", "schengen"]),
];
const READ: &str = "Read from the source named below; Quod can't check it against the world.";
const NON: &str = "The table has the countries of the European Union only. Some countries outside it take part in the Schengen area, so nothing can be said about this one.";

fn union(t: &str) -> Option<usize> {
    UNIONS.iter().position(|u| u.1.contains(&t))
}
fn member(c: &Country) -> Option<[u16; 3]> {
    MEMBERS.iter().find(|m| m.0 == c.iso2).map(|m| m.1)
}
fn cited(mut a: FactAnswer, claim: &str, value: String) -> FactAnswer {
    a.valid = "2026".into();
    a.receipts.push(receipt(claim, value, None, "", "2026", "europa"));
    a
}
/// "spain in the eu", with the verb of the question gone, and "which countries are in the eu". `t` is in small letters without signs.
pub(crate) fn ask(t: &str) -> Option<Result<FactAnswer, String>> {
    let cut = |t: &str, heads: &[&str]| heads.iter().find_map(|h| t.strip_prefix(h)).map(str::to_string);
    // When did spain join the eu
    if let Some((c, u)) = cut(t, &["when did ", "since when is ", "what year did ", "how long has "]).as_deref().and_then(|r| [" join ", " adopt ", " enter ", " in ", " been in ", " introduce ", " get "].iter().find_map(|v| r.split_once(v))) {
        let (c, u) = (country(c).ok()??, union(u)?);
        let name = c.names[0];
        return Some(match member(c).map(|m| m[u]).filter(|y| *y > 0) {
            Some(y) => Ok(cited(FactAnswer::new("country", format!("when {name} joined {}", UNIONS[u].0), y.to_string(), Status::Sourced, READ), &format!("{name} joined {}", UNIONS[u].0), y.to_string())),
            None if u == 2 && member(c).is_none() => Err(NON.into()),
            None => Err(format!("{name} is not in {}, by the table of 2026.", UNIONS[u].0)),
        });
    }
    if let Some(r) = cut(t, &["is ", "are ", "does "]) {
        let (c, u) = [" in ", " part of ", " a part of ", " a member of ", " member of ", " a member state of ", " belong to ", " inside ", " within ", " use ", " have "].iter().filter_map(|v| r.split_once(v)).find_map(|(c, u)| Some((c.to_string(), union(u)?))).or_else(|| Some((r.strip_suffix(" an eu country").or(r.strip_suffix(" an eu member")).or(r.strip_suffix(" an eu member state"))?.to_string(), 0)))?;
        let c = country(&c).ok()??;
        if c.is_group() {
            return None;
        }
        let (name, what) = (c.names[0], UNIONS[u].0);
        if u == 2 && member(c).is_none() {
            return Some(Err(NON.into()));
        }
        let since = member(c).map(|m| m[u]).filter(|y| *y > 0);
        // Some countries outside pay with the euro all the same
        if u == 1 && since.is_none() && c.currency == "EUR" {
            return Some(Ok(cited(FactAnswer::new("country", format!("whether {name} is in {what}"), format!("No, but {name} pays with the euro"), Status::Sourced, READ), &format!("members of {what}"), "21 countries".into())));
        }
        let text = since.map_or("No".into(), |y| format!("Yes, since {y}"));
        return Some(Ok(cited(FactAnswer::new("country", format!("whether {name} is in {what}"), text, Status::Sourced, READ), &format!("members of {what}"), format!("{} countries", MEMBERS.iter().filter(|m| m.1[u] > 0).count()))));
    }
    // Which countries are in it, and how many
    let t = t.strip_suffix(" are there").or(t.strip_suffix(" exist")).unwrap_or(t);
    let r = cut(t, &["which countries are ", "what countries are ", "how many countries are there ", "how many countries are ", "list of countries ", "list the countries ", "list countries ", "countries that are ", "countries ", "which countries ", "what countries ", "how many countries ", "list of ", "list ", "list all ", "all ", "name the ", "how many ", ""])?;
    let u = [
        "in ", "of ", "use ", "that use ", "using ", "have ", "with ", "belong to ", "members of ", "member states of ", "member countries of ", "part of ", "are in ", "are members of ", "are part of ",
    ].iter().find_map(|v| union(r.strip_prefix(v)?)).or_else(|| ["countries", "members", "member states", "member countries"].iter().find_map(|w| union(r.strip_suffix(w)?.trim())))?;
    let list: Vec<_> = MEMBERS.iter().filter(|m| m.1[u] > 0).collect();
    let names = list.iter().map(|m| country_name(m.0)).collect::<Vec<_>>().join(", ");
    let (what, n) = (UNIONS[u].0, list.len());
    // The source has the countries of the Union only, and others are in the Schengen area
    let all = if u == 2 { format!("{n} countries of the European Union, and some outside it") } else if t.starts_with("how many") { n.to_string() } else { format!("{n} countries") };
    let mut a = FactAnswer::new("ranking", format!("countries in {what}"), if t.starts_with("how many") { all } else { format!("{all}: {names}") }, Status::Sourced, READ);
    a.table = Some(Table { columns: vec!["country".into(), "since".into()], rows: list.iter().map(|m| vec![country_name(m.0).into(), m.1[u].to_string()]).collect() });
    if u == 1 {
        a.notes.push("Some small countries and territories outside the euro area pay with the euro as well.".into());
    }
    Some(Ok(cited(a, &format!("members of {what}"), format!("{n} countries"))))
}

#[cfg(test)]
mod tests {
    use crate::ask;
    #[test]
    fn members() {
        let say = |q: &str| ask(q).unwrap_or_else(|| panic!("{q}")).map(|a| a.text);
        for (q, a) in [
            ("is spain in the eu", "Yes, since 1986"), ("Is Norway in the EU?", "No"), ("is croatia in the eurozone", "Yes, since 2023"), ("is denmark in the euro area", "No"), ("is montenegro in the eurozone", "No, but Montenegro pays with the euro"),
            ("does poland use the euro", "No"), ("is the uk part of the european union", "No"), ("when did sweden join the eu", "1995"), ("how many countries are in the eu", "27"), ("how many eu countries are there", "27"), ("how many countries use the euro", "21"), ("is ireland in schengen", "No"),
        ] {
            assert_eq!(say(q).as_deref(), Ok(a), "{q}");
        }
        assert!(say("eu countries").unwrap().starts_with("27 countries: Austria, Belgium"));
        assert!(say("which countries use the euro").unwrap().contains("Slovakia"));
        assert!(say("schengen countries").unwrap().starts_with("25 countries of the European Union, and some outside it: Austria"));
        // Not in the table, and so not denied
        assert!(say("is switzerland in the schengen area").is_err());
        assert!(super::ask("is the euro in the eu").is_none() && super::ask("population of the eu").is_none());
    }
}
