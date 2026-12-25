//! States and provinces that people name as they name a country, with their capitals. New York is left to the town, and Georgia,
//! Washington and Victoria are asked about more often as something else; as capitals they are here too.
use crate::place::{done, plain};
use quod_area::{say, Cx, No, R};
use quod_expr::Expr;

const ALL: &[(&str, &str)] = &[
    ("United States", "Alabama:Montgomery|Alaska:Juneau|Arizona:Phoenix|Arkansas:Little Rock|California:Sacramento|Colorado:Denver|Connecticut:Hartford|Delaware:Dover|Florida:Tallahassee|Georgia:Atlanta|Hawaii:Honolulu|Idaho:Boise|Illinois:Springfield|Indiana:Indianapolis|Iowa:Des Moines|Kansas:Topeka|Kentucky:Frankfort|Louisiana:Baton Rouge|Maine:Augusta|Maryland:Annapolis|Massachusetts:Boston|Michigan:Lansing|Minnesota:Saint Paul|Mississippi:Jackson|Missouri:Jefferson City|Montana:Helena|Nebraska:Lincoln|Nevada:Carson City|New Hampshire:Concord|New Jersey:Trenton|New Mexico:Santa Fe|New York:Albany|North Carolina:Raleigh|North Dakota:Bismarck|Ohio:Columbus|Oklahoma:Oklahoma City|Oregon:Salem|Pennsylvania:Harrisburg|Rhode Island:Providence|South Carolina:Columbia|South Dakota:Pierre|Tennessee:Nashville|Texas:Austin|Utah:Salt Lake City|Vermont:Montpelier|Virginia:Richmond|Washington:Olympia|West Virginia:Charleston|Wisconsin:Madison|Wyoming:Cheyenne"),
    ("Canada", "Alberta:Edmonton|British Columbia:Victoria|Manitoba:Winnipeg|New Brunswick:Fredericton|Newfoundland and Labrador:St. John's|Nova Scotia:Halifax|Ontario:Toronto|Prince Edward Island:Charlottetown|Saskatchewan:Regina|Yukon:Whitehorse|Nunavut:Iqaluit|Northwest Territories:Yellowknife"),
    ("Australia", "New South Wales:Sydney|Queensland:Brisbane|South Australia:Adelaide|Tasmania:Hobart|Victoria:Melbourne|Western Australia:Perth|Northern Territory:Darwin"),
    ("United Kingdom", "England:London|Scotland:Edinburgh|Wales:Cardiff|Northern Ireland:Belfast"),
    ("Germany", "Baden-Württemberg:Stuttgart|Bavaria,Bayern:Munich|Brandenburg:Potsdam|Hesse,Hessen:Wiesbaden|Mecklenburg-Vorpommern:Schwerin|Lower Saxony,Niedersachsen:Hannover|North Rhine-Westphalia,Nordrhein-Westfalen:Düsseldorf|Rhineland-Palatinate,Rheinland-Pfalz:Mainz|Saarland:Saarbrücken|Saxony,Sachsen:Dresden|Saxony-Anhalt,Sachsen-Anhalt:Magdeburg|Schleswig-Holstein:Kiel|Thuringia,Thüringen:Erfurt"),
];
/// Where the bare name means a town far more often, or a country.
const TOWNS: [&str; 5] = ["georgia", "new york", "washington", "victoria", "brandenburg"];

/// The state, its capital and the country. The name alone; "Ontario, California" is a town.
pub fn any(t: &str) -> Option<(&'static str, &'static str, &'static str)> {
    let t = plain(t);
    let t = t.strip_prefix("the ").unwrap_or(&t);
    let t = t.strip_suffix(" state").or(t.strip_prefix("state of ")).unwrap_or(t);
    ALL.iter().find_map(|(land, rows)| rows.split('|').find_map(|r| {
        let (names, capital) = r.split_once(':')?;
        names.split(',').any(|n| plain(n) == t).then(|| (names.split(',').next().unwrap_or(names), capital, *land))
    }))
}
/// Georgia alone is the country, and has to be called a state to be one.
pub fn read(t: &str) -> Option<Expr> {
    any(t).filter(|_| plain(t) != "georgia").map(|s| Expr::str(s.0))
}
/// The same where a place is asked for.
pub fn find(t: &str) -> Option<(&'static str, &'static str, &'static str)> {
    any(t).filter(|_| !TOWNS.contains(&plain(t).as_str()))
}
pub fn capital(cx: &mut Cx, a: &[Expr]) -> R {
    let Some((name, town, land)) = a[0].as_str().and_then(any) else { return cx.refuse(No::Input, "There is no state or province of this name here") };
    cx.note(say!("{name}, {land}", name, land));
    done(Expr::str(town))
}
