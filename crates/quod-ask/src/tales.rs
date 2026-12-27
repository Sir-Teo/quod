//! Little stories about one thing that a reader knows under a short name: "a stone is dropped from a 45 m tower. How long does it
//! take to hit the ground?" is the time to fall 45 m.
//!
//! Such a story is known by what must stand in it, by its measures, and by its question. Every other word has to be one of those that
//! change nothing here. A word on no list says something more, and then the story is not told.
use crate::words::{fits, has_word};
use quod_num::Rat;

type Said = (String, Option<String>);
/// Words that say nothing in any of the stories
const FILL: &str = "a an the is are was were it its this that of from at in on to by for with and what how when will would does do did be there then so if i we you he she they my your his her their has have gets get take takes go goes give me find calculate if long far fast high tall much many me one initial speed about velocity time distance height same";

struct Tale {
    /// Of each of these groups one word stands there
    must: &'static [&'static str],
    may: &'static str,
    /// The measures: metres, seconds, metres per second, degrees, plain numbers and per cent, as m s v a n p
    takes: &'static str,
    /// A word that has to stand in the question, the question that is known, and what goes without saying
    asks: &'static [(&'static str, &'static str, &'static str)],
}
const AIR: &str = "Without the drag of the air";
const TALES: &[Tale] = &[
    Tale {
        must: &["dropped drop drops falls fall fell falling"], may: "stone ball rock coin object body brick apple hammer top edge roof tower building bridge cliff well window balcony ground floor bottom hit hits reach reaches strike strikes land lands until before straight down off rest impact",
        takes: "m", asks: &[("fast", "speed after falling $m1", AIR), ("speed", "speed after falling $m1", AIR), ("velocity", "speed after falling $m1", AIR), ("long", "time to fall $m1", AIR), ("when", "time to fall $m1", AIR), ("time", "time to fall $m1", AIR)],
    },
    Tale {
        must: &["accelerates accelerate accelerating speeds sped", "0 rest standstill"], may: "car train motorbike motorcycle bike bus plane truck lorry up constant constantly uniformly acceleration cover covers travel travels which standing distance",
        takes: "vvs", asks: &[("", "a car accelerates from $v1 to $v2 in $s1", "")],
    },
    Tale {
        must: &["thrown kicked launched fired shot hit projectile", "angle"], may: "ball stone football golf arrow object projectile cannonball horizontal ground above up away range maximum reach reaches land lands air stay stays fly flies level flight",
        takes: "av", asks: &[("", "projectile at $v1 at $a1", AIR)],
    },
    Tale {
        must: &["tree tower building mast flagpole pole church chimney lighthouse house cliff statue", "angle elevation"], may: "away top seen foot base standing stand see look looking up under appears point ground",
        takes: "am", asks: &[("", "Quantity[N[$mn*Tan[$an Degree]], \"$mu\"]", "This is the height above the eye that measured the angle, on level ground: the distance times the tangent of the angle")],
    },
    Tale {
        must: &["fence fencing", "river wall barn house stream"], may: "farmer wants want field garden rectangular rectangle enclose biggest largest maximum greatest most next along beside against can area should size build pen wants dimensions side sides possible bank",
        takes: "m", asks: &[("", "largest area against a wall with $m1 of fence", "")],
    },
    Tale {
        must: &["fence fencing"], may: "farmer wants want field garden rectangular rectangle enclose biggest largest maximum greatest most can area should size build pen dimensions possible",
        takes: "m", asks: &[("", "largest rectangle with perimeter $m1", "")],
    },
    Tale {
        must: &["box", "square", "cutting cut", "corners corner", "largest biggest maximum greatest most"], may: "open without lid made sheet cardboard card metal paper tin piece squares equal each volume out up folding folded fold sides off possible can top make",
        takes: "m", asks: &[("", "maximum of x*($mn - 2x)^2 on [0, $mn/2]", "x is the side of the squares that are cut out, and the largest value is the volume, both in $mu and its cube")],
    },
    Tale {
        must: &["bounces bounce bouncing rebounds rebound"], may: "losing loses lose ball dropped back up each every previous last total travel travels altogether before stops stopping all until comes rest falls time",
        takes: "mp", asks: &[("total", "Quantity[$mn*(1 + $pn/100)/(1 - $pn/100), \"$mu\"]", "The falls and the rises form two geometric series, and all of the infinitely many bounces are counted"), ("altogether", "Quantity[$mn*(1 + $pn/100)/(1 - $pn/100), \"$mu\"]", "The falls and the rises form two geometric series, and all of the infinitely many bounces are counted")],
    },
    Tale {
        must: &["pipe pipes tap taps pump pumps hose hoses", "both together", "fills fill filled"], may: "litres liters litre liter gallons tank pool bath tub cistern basin another other second first alone empty full hold holds hours minutes",
        takes: "ss", asks: &[("", "1/(1/($s1) + 1/($s2))", "What each of them fills in an hour was added")],
    },
    Tale {
        must: &["upstream", "back downstream"], may: "boat ship ferry swimmer boatman kayak canoe river current stream flow flows rows row swims travels covers still water again same rower",
        takes: "mss", asks: &[("current", "($m1/($s2) - $m1/($s1))/2 in $mu/$su", "Against the stream the boat is slower by the speed of the water, and with it faster by as much"), ("stream", "($m1/($s2) - $m1/($s1))/2 in $mu/$su", "Against the stream the boat is slower by the speed of the water, and with it faster by as much"), ("still", "($m1/($s2) + $m1/($s1))/2 in $mu/$su", "The speed in still water is the mean of the speeds with the stream and against it")],
    },
    Tale {
        must: &["towards toward", "meet pass"], may: "two trains cars cyclists people apart drive drives travel travelling travels each other start leave move moving km/h stations towns cities same until walk ride",
        takes: "mvv", asks: &[("", "two trains $m1 apart drive towards each other at $v1 and $v2 when do they meet", "")],
    },
    Tale {
        must: &["opposite", "apart"], may: "two cars trains cyclists people start starts leave leaves drive drives travel travels ride walk directions direction place point town station after hours km",
        takes: "svv", asks: &[("", "($v1 + $v2) * ($s1) in km", "Going apart, their speeds add up")],
    },
    Tale {
        must: &["bridge tunnel platform", "train"], may: "cross crosses pass passes passing crossing completely through past entirely metres whole",
        takes: "mmv", asks: &[("", "($m1 + $m2) / ($v1) in s", "From the first wheel on it to the last wheel off it: the length of the train counts too")],
    },
    Tale {
        must: &["ladder", "wall"], may: "leans leaning against foot bottom base away up reach reaches stands house top",
        takes: "mm", asks: &[("", "Quantity[N[Sqrt[$mn^2 - $mo^2]], \"$mu\"]", "Ladder, wall and ground form a right triangle")],
    },
];

struct Measure {
    kind: char,
    number: String,
    unit: String,
}
/// The kind of measure that a unit belongs to
fn kind(u: &str) -> Option<char> {
    if matches!(u, "%" | "percent" | "per-cent") { return Some('p') }
    if matches!(u, "°" | "degrees" | "degree" | "deg") { return Some('a') }
    let d = quod_area::unit::unit(u)?.dim;
    [("m", 'm'), ("s", 's'), ("m/s", 'v')].iter().find(|x| quod_area::unit::unit(x.0).is_some_and(|y| y.dim == d)).map(|x| x.1)
}
fn plain(t: &str) -> bool {
    !t.is_empty() && t.bytes().all(|b| b.is_ascii_digit() || b == b'.') && t.parse::<f64>().is_ok()
}
/// The words without points and commas, in small letters, with the units as they are written
fn words(t: &str) -> Vec<String> {
    let t = t.replace(['?', '!', ';', '\u{2019}'], " ").replace(": ", " ").replace("per hour", "/h").replace("percent", "%");
    let mut out: Vec<String> = vec![];
    for w in t.split_whitespace().map(|w| w.trim_matches([',', '.', '"'])).filter(|w| !w.is_empty()) {
        // 45m, 32°, 80%
        let cut = w.find(|c: char| !c.is_ascii_digit() && c != '.').unwrap_or(w.len());
        match out.last_mut() {
            _ if cut > 0 && cut < w.len() && kind(&w[cut..]).is_some() => out.extend([w[..cut].to_string(), w[cut..].to_string()]),
            Some(p) if w.starts_with("/h") => p.push_str(w),
            _ => out.push(w.to_string()),
        }
    }
    out
}
fn measures(w: &[String]) -> (Vec<Measure>, Vec<String>) {
    let (mut v, mut rest): (Vec<Measure>, Vec<String>) = (vec![], vec![]);
    let mut k = 0;
    while k < w.len() {
        if plain(&w[k]) {
            // "at 80 and 120 km/h", "from 0 to 100 km/h": the unit stands behind the last of them
            let at = |k: usize| w.get(k).and_then(|u| Some((kind(u)?, u.clone())));
            let number = w[k].clone();
            let (kind, unit) = if let Some(own) = at(k + 1) {
                k += 1;
                own
            } else if matches!(w.get(k + 1).map(String::as_str), Some("and" | "to" | "or")) && w.get(k + 2).is_some_and(|n| plain(n)) {
                at(k + 3).unwrap_or(('n', String::new()))
            } else {
                ('n', String::new())
            };
            k += 1;
            v.push(Measure { kind, number, unit });
        } else {
            rest.push(w[k].to_lowercase());
            k += 1;
        }
    }
    (v, rest)
}
/// The question that such a story stands for, if none of its words says more
fn told(t: &str) -> Option<Said> {
    TALES.iter().find_map(|x| known(t, x)).filter(|x| x.1.is_empty()).map(|x| x.0)
}
/// What to say of a story that is nearly known: the word that is one too many, and the question without it
pub fn unread(t: &str) -> Option<String> {
    let (said, odd) = TALES.iter().filter_map(|x| known(t, x)).min_by_key(|x| x.1.len()).filter(|x| (1..3).contains(&x.1.len()))?;
    let odd = odd.iter().map(|w| format!("“{w}”")).collect::<Vec<_>>().join(" and ");
    let ask = if said.0.starts_with("Quantity") { String::new() } else { format!(" Without it, this can be asked: \"{}\".", said.0) };
    Some(format!("This story is nearly one that is known here, but {odd} in it was not understood and may change the answer.{ask}"))
}
/// The same with the words that are on no list
fn known(t: &str, tale: &Tale) -> Option<(Said, Vec<String>)> {
    let w = words(t);
    let (mut v, rest) = measures(&w);
    let must = |g: &&str| g.split(' ').any(|m| rest.iter().any(|r| r == m) || m == "0" && v.iter().any(|q| q.number == "0"));
    if !tale.must.iter().all(must) { return None }
    let own = |r: &str| FILL.split(' ').chain(tale.may.split(' ')).chain(tale.must.iter().flat_map(|g| g.split(' '))).any(|m| m == r);
    let odd: Vec<String> = rest.iter().filter(|r| !own(r)).cloned().collect();
    let has = |x: &str| rest.iter().any(|r| r == x);
    // From rest is from 0
    if tale.takes == "vvs" && v.len() == 2 && (has("rest") || has("standstill")) { v.insert(0, Measure { kind: 'v', number: "0".into(), unit: v.iter().find(|q| q.kind == 'v')?.unit.clone() }) }
    // How large the tank is makes no difference to the time that both of them take
    if tale.takes == "ss" && ["litres", "liters", "litre", "liter", "gallons"].iter().any(|u| has(u)) {
        if v.iter().filter(|q| q.kind == 'n').count() != 1 { return None }
        v.retain(|q| q.kind != 'n');
    }
    // "loses 20 % of its height" leaves 80
    if tale.takes == "mp" && (has("losing") || has("loses") || has("lose")) {
        let q = v.iter_mut().find(|q| q.kind == 'p')?;
        q.number = crate::numbers::plain(&(Rat::from(100) - Rat::parse(&q.number)?));
    }
    v.sort_by_key(|q| tale.takes.find(q.kind));
    if v.iter().map(|q| q.kind).ne(tale.takes.chars()) { return None }
    let (_, to, note) = tale.asks.iter().find(|a| a.0.is_empty() || has(a.0))?;
    let of = |k: char, n: usize| v.iter().filter(|q| q.kind == k).nth(n);
    // Nobody is faster against the stream
    if tale.must[0] == "upstream" && of('s', 0)?.unit == of('s', 1)?.unit && of('s', 0)?.number.parse::<f64>().ok()? <= of('s', 1)?.number.parse::<f64>().ok()? { return None }
    if tale.must[0] == "ladder" && !(of('m', 0)?.unit == of('m', 1)?.unit && of('m', 0)?.number.parse::<f64>().ok()? > of('m', 1)?.number.parse::<f64>().ok()?) { return None }
    let fill = |t: &str| {
        let mut t = t.to_string();
        for k in ['m', 's', 'v', 'a', 'p'] {
            for (n, i) in [(0, "1"), (1, "2")] {
                if let Some(q) = of(k, n) { t = t.replace(&format!("${k}{i}"), &format!("{} {}", q.number, if k == 'a' { "degrees" } else { &q.unit })) }
            }
            if let Some(q) = of(k, 0) { t = t.replace(&format!("${k}n"), &q.number).replace(&format!("${k}u"), short(&q.unit)) }
            if let Some(q) = of(k, 1) { t = t.replace(&format!("${k}o"), &q.number) }
        }
        t
    };
    Some(((fill(to), (!note.is_empty()).then(|| fill(note))), odd))
}
/// A unit as it stands in a formula
fn short(u: &str) -> &str {
    match u { "hours" | "hour" => "h", "minutes" | "minute" => "min", "seconds" | "second" => "s", "metres" | "meters" | "metre" | "meter" => "m", "kilometres" | "kilometers" => "km", "miles" => "mile", "feet" => "ft", u => u }
}
/// Stories whose numbers have to stay in order. The points and commas are gone, and "$1" is what the first piece stands for.
const TOLD: &[(&str, &str, &str)] = &[
    ("(a|the|my) (savings) bank|account pays # (interest) (a|per) (year) how much is|are # (worth) after|in #", "$2 at $1 for $3", ""),
    ("how much|many (litres|liters) (of) paint (do) (i) (need) for a wall (of) # by|x # if # covers # m2|m^2", "$1 * $2 / ($4 m^2) * $3 in litre", "One coat, without doors and windows"),
    ("(a|the|my) clock|watch loses|gains # per|a|every|each day how much (time) (is|does|will|has) (it) (be) (wrong|lose|gain|lost|gained|off) after|in #", "$1 * ($2) / (1 day) in minutes", "It goes wrong by as much every day"),
    ("(a|the) lamp|bulb|heater|fan|tv|fridge|machine (with|of|uses) # (is) (on) (runs) (for) # a|per|every|each day how many|much kwh (does|is) (it) (use|that) in|for # days", "$1 * $2 * $3 in kWh", ""),
    ("(a|the) * travels|goes|moves|flies|runs|drives|walks (at) # how far (does|will|is) (it|he|she|that) (go|travel|move|fly|run|drive|walk|get) in|after #", "$2 * ($3)", ""),
    ("(a|the) (bacteria|bacterial) (population|culture|colony|number) (of) (bacteria|cells) doubles every # after how long|when is (it|the-population) (after) # times as large|big|many|much", "Quantity[N[$1n*Log[2, $2]], \"$1u\"]", "It doubles as often as 2 has to be multiplied by itself to give $2"),
    ("(if) # of * costs|cost # how much do|does|will|would # (of) (them|it) cost", "$3 * ($4) / ($1)", "The price goes with the amount"),
    ("* share|split|divide # (euros|dollars|pounds|sweets|coins) (among|between) (them|themselves) in|by (the) ratio (of) # how much|many (euros|dollars|pounds) (does|do|will|is) (each|everyone|they|the) (one) (get|gets|receive|have) (each)", "divide $2 in the ratio $3", ""),
    ("(if) # * make|makes|produce|build|pack|paint|dig|sew # * in # how long|many (minutes|hours|days) do|does|will|would (it) (take) # * need|take|make (for|to) (make|produce|build|pack|paint|dig|sew) # *", "$1 * $5 * $8 / ($3 * $6)", "All were taken to work equally fast"),
    ("(the|a) shadow of (a|the) * is # (long) while|and|when (a|the) # * has|casts (a) shadow (of) # (long) how tall|high is the *", "Quantity[N[$2n*$3n/$5n], \"$2u\"]", "The sun stands equally high for both, so heights and shadows are in the same ratio"),
    ("(the|a) * casts|has|throws (a) shadow (of|that-is) # (long) while|and|when (at-the-same-time) (a|the) # * casts|has|throws (a) shadow (of|that-is) # (long) how tall|high is the *", "Quantity[N[$2n*$3n/$5n], \"$2u\"]", "The sun stands equally high for both, so heights and shadows are in the same ratio"),
    ("(in|of) (a) (class|group|club|school|town) (of) # * # * (and) # * (and) # * both how many * neither (of) (them) (*)", "$1 - ($3 + $5 - $7)", "Those who do both were counted twice, once in each of the two numbers"),
    ("(a|an|the) * rides|drives|runs|walks|travels|goes|covers|flies|cycles|swims|jogs # in # how-fast|what (is|was) (his|her|its|the|their) (average|mean) (speed) (is|was) (he|she|it) (speed) in *", "$2 / ($3) in $4", "The mean over all of the way"),
    ("(a|an|the) (tank|barrel|bucket|pool|battery) (with|of|has|holds|contains) # (and) (it) loses|leaks|drains|uses # per|a|every|each * (and) when|how-long (is|will|until|does) (it) (the-tank) (be|is|take|last) (it) (until|to) (empty) (it) (is|be) (empty)", "$1 / ($2 / (1 $3))", "It loses as much all the time"),
    ("(a|the) wheel (with|of|has) (a) (diameter) (of) # (in) (diameter) (and) (it) turns|rotates|spins (round) # times how far does|will|has (it|the-wheel) (go|roll|travel|gone|rolled|travelled|move)", "Quantity[N[Pi*$1n*$2], \"$1u\"]", "In one turn it rolls once its circumference, pi times the diameter"),
    ("(a|the) wheel (with|of|has) (a) radius (of) # (and) (it) turns|rotates|spins (round) # times how far does|will|has (it|the-wheel) (go|roll|travel|gone|rolled|travelled|move)", "Quantity[N[2*Pi*$1n*$2], \"$1u\"]", "In one turn it rolls once its circumference, twice pi times the radius"),
    ("(a|the) (cup|mug) (of) (hot) tea|coffee|water|soup|milk|cocoa cools|cooled|cooling (down) from # (degrees|°c|c) to # (degrees|°c|c) in|within|after # in (a) room|kitchen|surroundings (of|at|with|that|is) # (degrees|°c|c) when|how-long (does|do|will|until) (it|is) (it) (be|at|take) (to) (reach|get|cool) (to) (at) # (degrees|°c|c)", "something cools from $1 to $2 in $3 in a room at $4 when is it $5", ""),
    ("(the) (a) population|number|sales|income|price|value (of) (a|the|this|my) (town|city|country|village|company|house|firm|state|region) grew|rose|increased|went-up|grows (from) # to # in|within|over # (what|find|calculate) (is|was) (the) yearly|annual (average|mean) growth|rate (rate) (of) (growth|increase)", "annual growth rate from $1 to $2 in $3", ""),
    ("(the) (a) (price) (of) * costs|cost|is|are # (a|per|each) * (and) (if) i|we need|want|buy|take # * how much (is|do|does) (that|it|this|i|we) (cost|pay|have) (to) (pay) (altogether|in-total)", "$2 * $5", ""),
    ("(the) * costs|cost|are # each (and) (if) i|we need|want|buy|take # (*) how much (is|do|does) (that|it|this|i|we) (cost|pay|have) (to) (pay) (altogether|in-total)", "$2 * $3", ""),
    ("# over|in # what is the (pump|flow|flow-rate) rate (is|that) in *", "$1 / ($2) in $3", ""),
    ("dilute # of # to # how much|many (ml|water) (of) (water) (do|does|is|must|should) (i|to|it) (add|need|have|be|take) (to) (add|added) (needed)", "dilute $1 of $2 to $3", ""),
    ("(a|the) mass (and|on) (a) spring (and) damper (with|of|has) (mass) m|mass = # (and) c|damping = # (and) k|stiffness = #", "damping ratio of 1/(($1)*s^2 + ($2)*s + ($3))", "Read as m x'' + c x' + k x = force, in units that belong together"),
    ("(the) thevenin (equivalent) (voltage|resistance|circuit) (of|for) # (and|source|with) # (and) # (divider) (voltage) (divider)", "{\"voltage\" -> Quantity[$1n*$3n/($2n + $3n), \"V\"], \"resistance\" -> Quantity[$2n*$3n/($2n + $3n), \"ohm\"]}", "The source with the first resistor in line and the second across the output. Seen from there the two resistors lie in parallel"),
    ("(what) (is) (the) rafter length (for|of|with) (a) (span) (of) # (span) (and|at|with) (a) (pitch) (of) # degrees|degree|° (pitch|angle|slope)", "Quantity[N[$1n/(2*Cos[$2n Degree])], \"$1u\"]", "Half of the span divided by the cosine of the pitch, for a roof with two equal sides. What stands over the wall comes on top"),
    ("(what) (is) (a|the) deflection|sag|bend (of) (a|the) cantilever (beam) (of) # (long|length) (with|and) (a) (load|force|weight) (of) # (load) (at) (the|its) (free) (end|tip) e # i #", "$2 * ($1)^3 / (3 * $3 * $4) in mm", "Read as a load at the free end: F L³ / (3 E I), for a small bend and without the weight of the beam"),
];
/// "80 percent" and 45 as numbers of their unit
fn bare(t: &str) -> String {
    t.chars().take_while(|c| c.is_ascii_digit() || *c == '.').collect()
}
/// "A population of 500 bacteria doubles every 20 minutes. How many are there after 3 hours?"
fn grows(t: &str) -> Option<Said> {
    let c = fits(t, "(a|the) (colony|culture|population|sample|number) (of|with|starts|starting) (with) # * doubles|double|triples|triple every|each # how many (*) (are|will|is) (there|be) (there|be) after|in #").into_iter().next()?;
    if c[1].contains(|x: char| x.is_ascii_digit()) || has_word(c[1], &["not", "that", "never"]) { return None }
    let time = |t: &str| { let (n, u) = t.split_once(' ')?; let u = quod_area::unit::unit(u).filter(|u| u.coin.is_none() && u.pi == 0)?; Some((Rat::parse(n)? * u.factor.clone(), u.dim)) };
    let ((a, x), (b, y)) = (time(c[2])?, time(c[4])?);
    let base = if has_word(t, &["triples", "triple"]) { 3 } else { 2 };
    (x == y && a > Rat::from(0)).then(|| (format!("{} * {base}^({})", c[0], b / a), Some(format!("One factor {base} for each {}", c[2]))))
}
/// "Anna paints a room in 4 hours and Ben in 6 hours. How long do they take together?"
fn work(t: &str) -> Option<Said> {
    let c = fits(t, "* paints|paint|mows|mow|cleans|clean|digs|dig|builds|build|does|do|finishes|finish|completes|can-paint|can-mow|can-clean|can-dig|can-do|can-finish|can-build (a|the|this|an|same) * in # (and|but|while) * (paints|mows|cleans|digs|does|can|do) (it|the-same|the-same-job) in|takes|needs # (how-long|how-many-hours|how-many-minutes) (do|does|will|would) (it|they|both) (both) (take|need) (them|if|working|when|to) (they|do) (both) (work|it) together").into_iter().find(|c| c[2].contains(' ') && c[4].contains(' '))?;
    if [c[0], c[1], c[3]].iter().any(|x| x.contains(|x: char| x.is_ascii_digit()) || x.split(' ').count() > 3) { return None }
    Some((format!("1/(1/({}) + 1/({}))", c[2], c[4]), Some("What each of them does in an hour was added, as if they were not in each other's way".into())))
}
/// "I buy 3 apples at 0.50 each and 2 pears at 0.80 each. What do I pay?" and "Coffee costs 2.40 and a bun 1.80. How much do 3 coffees
/// and 2 buns cost?"
fn bill(t: &str) -> Option<Said> {
    let price = |x: &str| x.trim_start_matches(['$', '€', '£']).to_string();
    let bought = "(i|we|he|she) (buy|bought|buys|want|need|take|order) # * at|for # each|a-piece and # * at|for # each|a-piece what|how-much (do|does|did|is|must) (that|it|i|we|he|she) (the) (total|cost|pay) (to) (pay|cost) (altogether|in-total)";
    let fits_all = |c: &Vec<&str>, n: &[usize]| n.iter().all(|k| plain(&price(c[*k])));
    let of = |n: &str, p: &str, m: &str, q: &str| (format!("{n}*{} + {m}*{}", price(p), price(q)), None);
    if let Some(c) = fits(t, bought).into_iter().find(|c| fits_all(c, &[0, 2, 3, 5])) { return Some(of(c[0], c[2], c[3], c[5])) }
    let costs = "(a|an|the|one) * costs|cost # and (a|an|the|one) * (costs|cost) # how much|what do|does|is|are # * and # * (cost) (together|altogether|in-total)";
    let c = fits(t, costs).into_iter().find(|c| fits_all(c, &[1, 3, 4, 6]) && !c[2].ends_with("cost") && !c[2].ends_with("costs"))?;
    let same = |a: &str, b: &str| { let (a, b) = (a.to_lowercase(), b.to_lowercase()); a.trim_end_matches('s') == b.trim_end_matches('s') };
    if same(c[0], c[5]) && same(c[2], c[7]) { Some(of(c[4], c[1], c[6], c[3])) } else { (same(c[0], c[7]) && same(c[2], c[5])).then(|| of(c[6], c[1], c[4], c[3])) }
}
/// "A bag has 4 red, 5 blue and 3 green marbles. What is the chance of drawing two blue ones without putting the first back?"
fn urn(t: &str) -> Option<Said> {
    const THINGS: &str = "marbles|balls|marble|ball|beads|sweets|socks|ones|chips|cards|stones";
    let c = fits(t, &format!("(a|an|the|there|in) (is|are) (a) (bag|box|urn|jar|drawer|bowl|hat|sack) (has|contains|holds|with|there) (are) * {THINGS} (in) (it) (what) (is|are) (the) chance|probability|odds (of|that|to) (i) (drawing|draw|picking|pick|pulling|pull|taking|take|getting|get) (both|all) (are|of) * (when|if) (*)")).into_iter().next()?;
    let many = |w: &str| ["one", "two", "three", "four", "five", "six"].iter().position(|n| *n == w).map(|k| k + 1).or_else(|| w.parse().ok()).filter(|k| (1..1000).contains(k));
    let w: Vec<&str> = c[0].split(' ').filter(|x| *x != "and").collect();
    let kinds: Vec<(usize, &str)> = w.chunks(2).map(|p| if let [n, k] = p { Some((many(n)?, *k)) } else { None }).collect::<Option<_>>()?;
    let rest = [c[1], c.get(2).copied().unwrap_or("")].join(" ");
    let mut q = rest.split_whitespace().filter(|x| !THINGS.split('|').any(|y| y == *x));
    let (k, color) = (many(q.next()?)?, q.next()?);
    let tail = q.collect::<Vec<_>>().join(" ");
    let back = match &*tail { "" | "without replacement" | "without putting the first back" | "without putting them back" | "without putting any back" | "at once" | "in a row without replacement" | "in a row" => false, "with replacement" | "in a row with replacement" | "putting the first back" | "with putting the first back" => true, _ => return None };
    let own = kinds.iter().filter(|x| x.1 == color).map(|x| x.0).next()?;
    let all: usize = kinds.iter().map(|x| x.0).sum();
    if k > all { return None }
    Some((if back { format!("({own}/{all})^{k}") } else { format!("Binomial[{own}, {k}]/Binomial[{all}, {k}]") }, Some(format!("{own} of {all} are {color}, and {k} {} drawn, {}", if k == 1 { "is" } else { "are" }, if back { "each put back before the next" } else { "none of them put back" }))))
}
pub fn retold(t: &str) -> Option<Said> {
    if !t.contains(|c: char| c.is_ascii_digit()) { return None }
    if let Some(x) = told(t) { return Some(x) }
    let t = words(&t.replace('=', " = ")).join(" ");
    grows(&t).or_else(|| urn(&t)).or_else(|| bill(&t)).or_else(|| work(&t)).or_else(|| TOLD.iter().find_map(|(p, to, note)| {
        let digits = |x: &str| x.starts_with(|c: char| c.is_ascii_digit());
        fits(&t, p).into_iter().filter(|c| p.split(' ').filter(|x| x.contains(['#', '*'])).zip(c.iter()).all(|(x, v)| if x.contains('#') { digits(v) && v.split(' ').count() < 4 } else { !digits(v) && v.split(' ').count() < 5 && !has_word(v, &["not", "without", "except"]) })).find_map(|c| {
        // "1.75 per litre" and "40 litres" have to speak of one measure
        if *to == "$2 * $5" {
            let one = |x: &str| x.trim_end_matches('s').to_string();
            if one(c[2]) != one(c[4]) && quod_area::unit::unit(c[2]).zip(quod_area::unit::unit(c[4])).is_none_or(|(a, b)| a.dim != b.dim || a.factor != b.factor) { return None }
            return Some((format!("{} * {}", bare(c[1]), bare(c[3])), Some(format!("{} for each {}", c[1], one(c[2])))));
        }
        let unit = |k: usize| c.get(k).map_or("", |x| x[bare(x).len()..].trim());
        let one = |k: usize| unit(k).trim_end_matches('s').to_string();
        match *to {
            // Ways are ridden and not litres
            _ if to.starts_with("$2 / ($3) in") && !(kind(unit(1)) == Some('m') && kind(unit(2)) == Some('s')) => return None,
            _ if to.starts_with("$1 * $2 / ($4 m^2)") && !(kind(unit(0)) == Some('m') && kind(unit(1)) == Some('m') && matches!(unit(2), "litre" | "liter" | "l" | "litres" | "liters")) => return None,
            _ if *to == "$1 * $2 * $3 in kWh" && kind(unit(1)) != Some('s') => return None,
            _ if *to == "$2 * ($3)" && !(kind(unit(1)) == Some('v') && kind(unit(2)) == Some('s')) => return None,
            _ if *to == "$3 * ($4) / ($1)" && (unit(0) != unit(3) || unit(0).is_empty() || quod_area::unit::unit(unit(0)).is_none()) => return None,
            _ if p.contains("shadow") && !(unit(1) == unit(2) && unit(2) == unit(4) && !unit(1).is_empty()) => return None,
            _ if to.starts_with("$1 * $5") => {
                let same = |a: usize, b: usize| c[a].trim_end_matches('s') == c[b].trim_end_matches('s');
                if !same(1, 6) || !same(3, 8) || kind(unit(4)) != Some('s') { return None }
            }
            _ if to.starts_with("$1 / ($2 /") && (one(0) != one(1) || one(0).is_empty() || kind(c[2]) != Some('s')) => return None,
            _ if to.starts_with("$1 - (") => {
                let n: Vec<i64> = [0, 2, 4, 6].iter().map(|k| c[*k].parse().ok()).collect::<Option<_>>()?;
                if n[3] > n[1].min(n[2]) || n[1] + n[2] - n[3] > n[0] { return None }
            }
            _ => {}
        }
        let fill = |s: &str| c.iter().enumerate().fold(s.to_string(), |s, (k, x)| s.replace(&format!("${}n", k + 1), &bare(x)).replace(&format!("${}u", k + 1), short(x[bare(x).len()..].trim())).replace(&format!("${}", k + 1), x));
        Some((fill(to), (!note.is_empty()).then(|| fill(note))))
        })
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn known_under_a_short_name() {
        for (q, a) in [
            ("a stone is dropped from a 45 m tower. how long does it take to hit the ground?", "time to fall 45 m"), ("a car accelerates from 0 to 100 km/h in 8 s. what is the acceleration and how far does it go?", "a car accelerates from 0 km/h to 100 km/h in 8 s"),
            ("A ball is thrown at 20 m/s at an angle of 30 degrees. How far does it go and how high?", "projectile at 20 m/s at 30 degrees"), ("From 50 m away the top of a tree is seen at an angle of 32 degrees. How tall is the tree?", "Quantity[N[50*Tan[32 Degree]], \"m\"]"),
            ("Two trains 300 km apart drive towards each other at 80 and 120 km/h. When do they meet?", "two trains 300 km apart drive towards each other at 80 km/h and 120 km/h when do they meet"), ("A population of 500 bacteria doubles every 20 minutes. How many are there after 3 hours?", "500 * 2^(9)"),
            ("A boat goes 24 km upstream in 3 hours and back in 2 hours. How fast is the current?", "(24 km/(2 hours) - 24 km/(3 hours))/2 in km/h"), ("One pipe fills a tank in 4 hours and another in 6 hours. How long do both take together?", "1/(1/(4 hours) + 1/(6 hours))"),
            ("petrol costs 1.75 per litre and i need 40 litres how much is that", "1.75 * 40"), ("A cup of tea cools from 95 to 70 degrees in 5 minutes in a room at 20. When will it be 50?", "something cools from 95 to 70 in 5 minutes in a room at 20 when is it 50"),
            ("A 5 m ladder leans against a wall. Its foot is 1.5 m away from the wall. How high does it reach?", "Quantity[N[Sqrt[5^2 - 1.5^2]], \"m\"]"), ("1 litre over 10 hours what is the pump rate in ml/h", "1 litre / (10 hours) in ml/h"),
            ("A bag has 4 red, 5 blue and 3 green marbles. What is the chance of drawing two blue ones without putting the first back?", "Binomial[5, 2]/Binomial[12, 2]"), ("mass spring damper m=1 c=0.5 k=4", "damping ratio of 1/((1)*s^2 + (0.5)*s + (4))"),
            ("a ball is dropped from 2 m and loses 20 % of its height at each bounce. how far does it travel in total?", "Quantity[2*(1 + 80/100)/(1 - 80/100), \"m\"]"), ("A tank holds 500 litres. One pipe fills it in 4 hours and another in 6 hours. How long do both take together?", "1/(1/(4 hours) + 1/(6 hours))"),
            ("Tom can mow the lawn in 2 hours and Jim in 3 hours. How long do they need together?", "1/(1/(2 hours) + 1/(3 hours))"), ("If 5 machines make 5 widgets in 5 minutes how long do 100 machines need for 100 widgets", "5 * 5 minutes * 100 / (5 * 100)"),
            ("A shadow of a tree is 12 m long while a 1.8 m man has a shadow of 2.4 m. How tall is the tree?", "Quantity[N[12*1.8/2.4], \"m\"]"), ("In a class of 30 students 18 play football and 15 play tennis and 6 play both. How many play neither?", "30 - (18 + 15 - 6)"),
            ("A cyclist rides 45 km in 2.5 hours. What is his speed in m/s?", "45 km / (2.5 hours) in m/s"), ("a tank with 200 l loses 5 l per minute. when is it empty", "200 l / (5 l / (1 minute))"), ("a wheel with 70 cm diameter turns 500 times. how far does it go", "Quantity[N[Pi*70*500], \"cm\"]"),
            ("I buy 3 apples at 0.50 each and 2 pears at 0.80 each. What do I pay?", "3*0.50 + 2*0.80"), ("Coffee costs 2.40 and a bun 1.80. How much do 3 coffees and 2 buns cost?", "3*2.40 + 2*1.80"), ("if 4 kg of potatoes cost 5.20 how much do 7 kg cost", "5.20 * (7 kg) / (4 kg)"),
            ("Two cars start from the same place and drive in opposite directions at 60 and 80 km/h. How far apart are they after 2 hours?", "(60 km/h + 80 km/h) * (2 hours) in km"), ("A train is 200 m long and goes 72 km/h. How long does it take to cross a bridge of 400 m?", "(200 m + 400 m) / (72 km/h) in s"),
            ("sound travels 343 m/s. how far in 5 seconds", "343 m/s * (5 seconds)"), ("Three brothers share 120 euros in the ratio 1:2:3. How much does each get?", "divide 120 in the ratio 1:2:3"),
            ("Anna paints a room in 4 hours and Ben in 6 hours. How long do they take together?", "1/(1/(4 hours) + 1/(6 hours))"), ("The population of a town grew from 12000 to 15000 in 5 years. What is the yearly growth rate?", "annual growth rate from 12000 to 15000 in 5 years"),
        ] {
            assert_eq!(retold(q).map(|x| x.0).as_deref(), Some(a), "{q}");
        }
    }
    /// One word more, a measure that is left over, or a question about something else
    #[test]
    fn not_these() {
        for q in [
            "a stone is dropped from a 45 m tower on the moon. how long does it take?", "a stone is thrown down from a 45 m tower. how long does it take?", "a stone of 2 kg is dropped from a 45 m tower. how long does it take?",
            "petrol costs 1.75 per litre and i need 40 gallons how much is that", "two trains 300 km apart drive away from each other at 80 and 120 km/h when do they meet",
        ] {
            assert_eq!(retold(q), None, "{q}");
        }
        assert!(unread("a stone is dropped from a 45 m tower on the moon. how long does it take?").is_some_and(|m| m.contains("“moon”")) && unread("what is 45 m in feet").is_none());
    }
}
