//! Little stories about one thing that a reader knows under a short name: "a stone is dropped from a 45 m tower. How long does it
//! take to hit the ground?" is the time to fall 45 m.
//!
//! Such a story is known by what must stand in it, by its measures, and by its question. Every other word has to be one of those that
//! change nothing here. A word on no list says something more, and then the story is not told.
use crate::teller::{Pair, Said};
use crate::words::{fits, has_word};
use quod_num::Rat;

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
        // "the final (60%)"
        let w = w.strip_prefix('(').and_then(|x| x.strip_suffix("%)")).filter(|x| plain(x)).map_or(w, |x| &w[1..x.len() + 2]);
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
fn told(t: &str) -> Option<Pair> {
    TALES.iter().find_map(|x| known(t, x)).filter(|x| x.1.is_empty()).map(|x| x.0)
}
/// What to say of a story that is nearly known: the word that is one too many, and the question without it
pub fn unread(t: &str) -> Option<String> {
    if let Some(m) = crate::rates::unbegun(t) { return Some(m) }
    let (said, odd) = TALES.iter().filter_map(|x| known(t, x)).min_by_key(|x| x.1.len()).filter(|x| (1..3).contains(&x.1.len()))?;
    let were = if odd.len() == 1 { "was" } else { "were" };
    let odd = odd.iter().map(|w| format!("“{w}”")).collect::<Vec<_>>().join(" and ");
    let ask = if said.0.starts_with("Quantity") { String::new() } else { format!(" Without it, this can be asked: \"{}\".", said.0) };
    Some(format!("This story is nearly one that is known here, but {odd} in it {were} not understood and may change the answer.{ask}"))
}
/// The same with the words that are on no list
fn known(t: &str, tale: &Tale) -> Option<(Pair, Vec<String>)> {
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
pub(crate) const TOLD: &[(&str, &str, &str)] = &[
    ("(a|the|my) * reads # a|per|each|every day (and) (his|her|the|a|my|their) book|novel has # (pages) how many|long days (does|do|will|would) (he|she|i|they|it) (need|take) (to) (read|finish) (it|the-book)", "Ceiling[$3n/$2n]", "The last day may be a short one"),
    ("(my|the) * is # and counts # * (is) # (and) counts # (what-is) (my|the) (final|overall|total) mark|grade", "weighted average of $2n, $5n with weights $3n, $6n", "Each mark was counted with the weight that stands beside it"),
    ("(i|we) have # and it|this counts # what do i|we need in|on the final|exam (*) # to get #", "what do i need on the final to get $5n if i have $1n and the final counts $4n%", ""),
    ("(a|the) pizza|cake|pie|bar|loaf|tart is|was cut|divided into # (equal) slices|pieces|parts (and) i|we|he|she|you|they ate|eat|eats|take|took # (of-them|slices|pieces) what|which fraction (of) (it|the-pizza|the-cake|the-pie) (is|was) left", "($1n - $2n)/$1n", ""),
    ("(a|the|my) car|van|motorbike|motorcycle|truck uses|needs|takes|consumes # per # how far (can|does|will) (it|i|you|she|he) (go|drive|get|travel) with|on # (of) (petrol|fuel|diesel|gas)", "$3 / ($1) * $2", ""),
    ("how many # glasses|cups|bottles|mugs|portions|servings|jars (can|do|could) (i|you|we) (fill|pour|get|make) (from|out-of|with) (a|one) # (bottle|jug|can|barrel|tank|carton|pot|jar) (of) (water|milk|juice|wine|lemonade)", "$2 / ($1)", "Where the result is no whole number, the last one is not full"),
    ("(a|an|the) stone|ball|rock|coin|object|body falls|fell|drops|is-falling (freely) for # how far|deep does|did|has|will (it|the-stone|the-ball) (fall|fallen|drop|travel|go)", "how far does a stone fall in $1", ""),
    ("(a|the) wire|resistor|lamp|cable|heater|coil (with|has) (a) resistance (of) # (and) carries|has (a) (current) (of) # what (is) (the) voltage (drop) (across) (it)", "$1 * $2 in V", "Voltage is resistance times current"),
    ("(a|the) wire|resistor|lamp|cable|heater|coil of # (with|has) (a) resistance (of) # (and) carries|has (a) (current) (of) # what (is) (the) voltage (drop) (across) (it)", "$2 * $3 in V", "Voltage is resistance times current"),
    ("(the) water flows|runs|comes from|out-of a|the tap|hose|pipe|pump (at|with) # how long (does|will|to) (it) (take) (to) fill (a|the|up) (to) # (bathtub|bath|tub|tank|bucket|pool|barrel)", "$2 / ($1)", ""),
    ("(a|the|my) (savings) bank|account pays # (interest) (a|per) (year) how much (money) do|will|would i|we|you have after|in # with|from|for (a|the) (deposit|sum) (of) #", "$3 at $1 for $2", ""),
    ("(a|the) lift|elevator|truck|boat|bridge|shelf|table carries|holds|supports # (people|persons|boxes) with|of|weighing # each what|how-much is the total weight|force|load (of) (them|the-people) in newton|newtons|n", "$1n * $2 * 9.80665 m/s^2 in N", "Weight is mass times 9.80665 m/s², the standard gravity"),
    ("(a|the) snail|frog|worm|ant|beetle climbs|jumps|crawls # (up) (by|during|in|a|each|every|per) (the) day (and|but) slips|slides|falls (back|down) # (back|down) (at|during|in|by|each|every) (the) night how many|long days (does|do|will|to|until) (it|the-snail) (take|need) (to|it) (climb|reach|get) (out|up|to) (of) (the|a) (top) (of) (the|a) # (wall|well|pole|tree)", "Ceiling[($3n - $1n)/($1n - $2n)] + 1", "On the last day it is at the top before it can slip"),
    ("(in) (a|the) (survey|class|school|group|poll) (of) # of|out-of # * what|how-many percent|percentage|%|%age (is|are) (that|this)", "$1n as a percentage of $2n", ""),
    ("(a|the|my) * beats|blinks|ticks|turns|flaps|breathes # times|beats a|per|every|each minute how many times|beats|breaths|turns (is|are|does|do) (that|it|he|she|they) (beat|blink|tick|turn|make|breathe) in|a|per (a|an|one) hour|day|week", "", ""),
    ("* runs|walks|drives|rides|cycles|swims|reads|types|jogs # in # how long|many (minutes|hours) does|do|will|would (he|she|it|they|i|we) (need|take) (for|to) (run|walk|drive|ride|cycle|swim|read|type) #", "$3 * ($4) / ($2)", "At the same speed all the time"),
    ("(a|an|one|the) * costs|cost|is # (euros|dollars|pounds) how much|what do|does|would|will|are|is # * (cost)", "$3 * $2n", "The same price for each"),
    ("(a|the) rope|board|plank|ribbon|wire|pipe|string|cable|stick is # long (and) (it) (is) cut into pieces of # (each|long|length) how many pieces (are|do|can|will) (there|you|we|i|it) (get|be|give)", "$1 / ($2)", "What is less than a whole piece is left over"),
    ("(on) (a|the) map (,) # (is|are|stands-for|means|represents) # (in-reality|in-nature) how far|long is|are # (on-the-map)", "$2 * ($3) / ($1)", ""),
    ("(the) temperature|it was|is # degrees|° (celsius|c) (and|then) (it) fell|fallen|dropped|sank|falls|drops by # (degrees|°) (celsius|c) (what|how) (is|warm|cold) (is|the) (it|temperature) (now)", "$1 - $2", "In degrees"),
    ("(the) temperature|it was|is # degrees|° (celsius|c) (and|then) (it) rose|rises|climbed by # (degrees|°) (celsius|c) (what|how) (is|warm|cold) (is|the) (it|temperature) (now)", "$1 + $2", "In degrees"),
    ("(a|the) * costs|cost # # (people|friends|children|persons) share (it|the-price|the-cost) (equally) what|how-much does|do|must each|everyone (of-them) (have-to) (pay) (each)", "$2n/$3n", ""),
    ("(if) i|we pay|paid # for # how much is|are|do|does|would|for (i|we) (pay) (for) #", "$1 * ($3) / ($2)", "The price goes with the amount"),
    ("(a|the) square has|with (an|a) area (of) # how long is|are one|each|a|its|the side|sides", "side of a square with area $1", ""),
    ("(a|the) square has|with (a) perimeter (of) # how long is|are one|each|a|its|the side|sides", "side of a square with perimeter $1", ""),
    ("how fast does a # wheel (turning|spinning|rotating) (at|with) # rpm|revolutions-per-minute|turns-per-minute go|move|travel|roll", "Quantity[Pi*$1n*$2n/60, \"$1u/s\"]", "The length is read as the diameter: in one turn the wheel rolls pi times that far"),
    ("* earns|makes|gets|has # (a|per|each|every) (month|year|week) (and) (he|she) spends|pays|saves # % on|for (the|his|her) * how much (money) is|does|do (the|his|her|he|she|that|it) rent|spend|pay|save|that (on|for) (it|rent|that|the-rent)", "$3% of $2n", ""),
    ("(the) (3) angles of|in a triangle are in (the|a) ratio (of) # what|how-large|find (is|are) (the|they|all) (largest|smallest|biggest|3) (angles|angle)", "divide 180 in the ratio $1", "The angles of a triangle add up to 180 degrees"),
    ("(a|the|my) (savings) bank|account pays # (interest) (a|per) (year) how much is|are # (worth) after|in #", "$2 at $1 for $3", ""),
    ("how much|many (litres|liters) (of) paint (do) (i) (need) for a wall (of) # by|x # if # covers # m2|m^2", "$1 * $2 / ($4 m^2) * $3 in litre", "One coat, without doors and windows"),
    ("(a|the|my) clock|watch loses|gains # per|a|every|each day how much (time) (is|does|will|has) (it) (be) (wrong|lose|gain|lost|gained|off) after|in #", "$1 * ($2) / (1 day) in minutes", "It goes wrong by as much every day"),
    ("(a|the) lamp|bulb|heater|fan|tv|fridge|machine (with|of|uses) # (is) (on) (runs) (for) # a|per|every|each day how many|much kwh (does|is) (it) (use|that) in|for # days", "$1 * $2 * $3 in kWh", ""),
    ("(a|the) * travels|goes|moves|flies|runs|drives|walks (at) # how far (does|will|is) (it|he|she|that) (go|travel|move|fly|run|drive|walk|get) in|after #", "$2 * ($3)", ""),
    ("(a|the) (bacteria|bacterial) (population|culture|colony|number) (of) (bacteria|cells) doubles every # after how long|when is (it|the-population) (after) # times as large|big|many|much", "Quantity[N[$1n*Log[2, $2]], \"$1u\"]", "It doubles as often as 2 has to be multiplied by itself to give $2"),
    ("(if) # of * costs|cost # how much do|does|will|would # (of) (them|it) cost", "$3 * ($4) / ($1)", "The price goes with the amount"),
    ("* share|split|divide # (euros|dollars|pounds|sweets|coins) (among|between) (them|themselves) in|by (the) ratio (of) # how much|many (euros|dollars|pounds) (does|do|will|is) (each|everyone|they|the) (one) (get|gets|receive|have) (each)", "divide $2 in the ratio $3", ""),
    ("(if) # * make|makes|produce|build|pack|paint|dig|sew # * in # how long|many (minutes|hours|days) do|does|will|would (it) (take) # * need|take|make (for|to) (make|produce|build|pack|paint|dig|sew) # *", "$1 * $5 * $8 / ($3 * $6)", "All were taken to work equally fast"),
    ("(a|the) tank (of|with|that) (holds) # (is) fills|filled (with|at) # and|but loses|leaks (at) # (,) when|how-long (is|until|does) (it) (is|take) (to) (be|get|fill) (full)", "$1 / ($2 - $3)", "What runs out in a minute is taken off what runs in"),
    ("(the|a) shadow of (a|the) * is # (long) while|and|when (a|the) # * has|casts (a) shadow (of) # (long) how tall|high is the *", "$2 * ($3) / ($5)", "The sun stands equally high for both, so heights and shadows are in the same ratio"),
    ("(the|a) * casts|has|throws (a) shadow (of|that-is) # (long) while|and|when (at-the-same-time) (a|the) # * casts|has|throws (a) shadow (of|that-is) # (long) how tall|high is the *", "$2 * ($3) / ($5)", "The sun stands equally high for both, so heights and shadows are in the same ratio"),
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
fn grows(t: &str) -> Option<Pair> {
    let c = fits(t, "(a|the) (colony|culture|population|sample|number) (of|with|starts|starting) (with) # * doubles|double|triples|triple every|each # how many (*) (are|will|is) (there|be) (there|be) after|in #").into_iter().next()
        .or_else(|| fits(t, "(a|an|the|my) * of # (*) doubles|double|triples|triple|halves every|each # how much|many (*) (are|will|is) (there|be) (there|be|left|remain|remains) after|in #").into_iter().next().map(|c| vec![c[1], c[2], c[3], c[4], c[5]]))?;
    if c[1].contains(|x: char| x.is_ascii_digit()) || has_word(c[1], &["not", "that", "never"]) { return None }
    let time = |t: &str| { let (n, u) = t.split_once(' ')?; let u = quod_area::unit::unit(u).filter(|u| u.coin.is_none() && u.pi == 0)?; Some((Rat::parse(n)? * u.factor.clone(), u.dim)) };
    let ((a, x), (b, y)) = (time(c[2])?, time(c[4])?);
    let base = if has_word(t, &["triples", "triple"]) { "3" } else if has_word(t, &["halves"]) { "(1/2)" } else { "2" };
    (x == y && a > Rat::from(0)).then(|| (format!("{} * {base}^({})", c[0], b / a), Some(format!("One factor {base} for each {}", c[2]))))
}
/// "Anna paints a room in 4 hours and Ben in 6 hours. How long do they take together?"
fn work(t: &str) -> Option<Pair> {
    let c = fits(t, "* paints|paint|mows|mow|cleans|clean|digs|dig|builds|build|does|do|finishes|finish|completes|can-paint|can-mow|can-clean|can-dig|can-do|can-finish|can-build (a|the|this|an|same) * in # (and|but|while) * (paints|mows|cleans|digs|does|can|do) (it|the-same|the-same-job) in|takes|needs # (how-long|how-many-hours|how-many-minutes) (do|does|will|would) (it|they|both) (both) (take|need) (them|if|working|when|to) (they|do) (both) (work|it) together").into_iter().find(|c| c[2].contains(' ') && c[4].contains(' '))?;
    if [c[0], c[1], c[3]].iter().any(|x| x.contains(|x: char| x.is_ascii_digit()) || x.split(' ').count() > 3) { return None }
    Some((format!("1/(1/({}) + 1/({}))", c[2], c[4]), Some("What each of them does in an hour was added, as if they were not in each other's way".into())))
}
/// "I buy 3 apples at 0.50 each and 2 pears at 0.80 each. What do I pay?" and "Coffee costs 2.40 and a bun 1.80. How much do 3 coffees
/// and 2 buns cost?"
fn bill(t: &str) -> Option<Pair> {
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
/// "A shop sells pens at 1.20 and pads at 3.50. Lea buys 4 pens and 2 pads and pays with 20. How much change does she get?"
fn change(t: &str) -> Option<Pair> {
    let price = |x: &str| x.trim_start_matches(['$', '€', '£']).to_string();
    let c = fits(t, "(a|the) (shop|store|baker|kiosk) (sells) * at|for|cost|costs # (each) and * at|for|cost|costs # (each) * buys|bought|buy|takes # * and # * and pays|paid|pay with|by (a) # (note|bill) how much change|money does|do|will he|she|i|they get (back)").into_iter()
        .find(|c| [1, 3, 5, 7, 9].iter().all(|k| plain(&price(c[*k]))) && [0, 2, 4, 6, 8].iter().all(|k| !c[*k].contains(|x: char| x.is_ascii_digit()) && c[*k].split(' ').count() < 3))?;
    let same = |a: &str, b: &str| a.to_lowercase().trim_end_matches('s') == b.to_lowercase().trim_end_matches('s');
    let (a, b) = if same(c[0], c[6]) && same(c[2], c[8]) { (c[1], c[3]) } else if same(c[0], c[8]) && same(c[2], c[6]) { (c[3], c[1]) } else { return None };
    Some((format!("{} - ({}*{} + {}*{})", price(c[9]), c[5], price(a), c[7], price(b)), Some("What is paid less what it costs".into())))
}
/// "A bag has 4 red, 5 blue and 3 green marbles. What is the chance of drawing two blue ones without putting the first back?"
fn urn(t: &str) -> Option<Pair> {
    const THINGS: &str = "marbles|balls|marble|ball|beads|sweets|socks|ones|chips|cards|stones";
    // "I take one without looking. What is the chance that it is red?"
    let one = ["i take", "i draw", "i pick", "i pull out", "you take", "you draw"].iter().flat_map(|v| ["one", "a marble", "a ball", "one marble", "one ball"].map(|n| format!("{v} {n}"))).find_map(|p| t.split_once(&p).map(|(a, b)| (a.to_string(), b.to_string())));
    let t = &match one {
        Some((a, b)) if b.contains(" that it is ") => format!("{a}{}", b.trim_start_matches(" out").trim_start_matches(" without looking").trim_start_matches(" at random").replacen(" that it is ", " of drawing one ", 1).trim_start()),
        _ => t.to_string(),
    };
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
/// "A plant is 12 cm tall and grows 3 cm a week. How tall is it after 5 weeks?", "a candle burns 2 cm per hour, when is it burnt down",
/// "she earns 15 an hour, how much in 38 hours"
fn steady(t: &str) -> Option<Pair> {
    const PERIODS: &str = "minute|hour|day|week|month|year";
    let t = words(&["hour", "minute", "day", "week", "month", "year"].iter().fold(t.to_string(), |t, p| t.replace(&format!("per {p}"), &format!("a {p}")))).join(" ");
    // The period that the rate speaks of, which has to be that of the question too
    let one = |x: &str| x.trim_end_matches('s').to_string();
    let period = |c: &str| { let (n, u) = c.split_once(' ')?; (plain(n) && PERIODS.split('|').any(|p| p == one(u))).then(|| (n.to_string(), one(u))) };
    PERIODS.split('|').find_map(|p| {
        let each = format!("a|an|per|each|every {p}");
        let grows = format!("(a|an|the|my) * is # tall|long|high|deep|thick (and) (it) grows|rises|burns|shrinks|sinks|melts (by|down) # {each}");
        let up = has_word(&t, &["grows", "rises"]);
        if let Some(c) = fits(&t, &format!("{grows} how tall|long|high|deep|thick is|will (it) (be) after|in #")).into_iter().find(|c| kind(c[1][bare(c[1]).len()..].trim()) == Some('m') && kind(c[2][bare(c[2]).len()..].trim()) == Some('m')) {
            let (n, _) = period(c[3]).filter(|x| x.1 == p)?;
            let left = !up && c[1][bare(c[1]).len()..] == c[2][bare(c[2]).len()..] && bare(c[2]).parse::<f64>().ok()? * n.parse::<f64>().ok()? <= bare(c[1]).parse::<f64>().ok()?;
            return (up || left).then(|| (format!("{} {} {n} * ({})", c[1], if up { "+" } else { "-" }, c[2]), Some(format!("As much in every {p}"))));
        }
        if let Some(c) = fits(&t, &format!("{grows} when|how-long (is|does|until|will) (it) (is|be|last|burn) (burnt|burned|gone|used|melted) (down|up)")).into_iter().find(|c| !up && c[1][bare(c[1]).len()..] == c[2][bare(c[2]).len()..]) {
            return Some((format!("{} / ({}) * (1 {p})", c[1], c[2]), Some(format!("As much in every {p}"))));
        }
        let earns = format!("* earns|gets|makes|charges|saves|is-paid # (euros|dollars|pounds) {each} how much (money) does|do|will (he|she|it|they|i|we) (earn|get|make|charge|save|cost) in|for #");
        let c = fits(&t, &earns).into_iter().find(|c| plain(c[1].trim_start_matches(['$', '€', '£'])) && c[0].split(' ').count() < 4)?;
        let (n, _) = period(c[2]).filter(|x| x.1 == p)?;
        Some((format!("{} * {n}", c[1].trim_start_matches(['$', '€', '£'])), Some(format!("The same for every {p}"))))
    })
}
/// "Scale 1:50000, 4 cm on the map, how many km?"
fn mapped(t: &str) -> Option<Pair> {
    let c = fits(t, "(on|with|at) (a|the) (map) scale|map (of|is|with) (scale) (of) # (,) (a) (distance) (of) # (on) (the|a) (map) how many|far km|m|metres|meters|miles|kilometres|kilometers|is (is|are) (that|it) (in-reality|in-nature|really)").into_iter().find(|c| kind(c[1][bare(c[1]).len()..].trim()) == Some('m'))?;
    let n = c[0].strip_prefix("1:").map(|n| n.replace([',', '.'], "")).filter(|n| plain(n))?;
    let to = ["miles", "metres", "meters", "m"].iter().find(|u| has_word(t, &[u])).filter(|u| t.contains(&format!("many {u}"))).unwrap_or(&"km");
    Some((format!("{} * {n} in {to}", c[1]), Some(format!("On the map everything is {n} times smaller"))))
}
/// "The ratio of boys to girls is 3:5 and there are 40 children. How many boys are there?"
fn parted(t: &str) -> Option<Pair> {
    let c = fits(t, "(if) (the) ratio of * to * is # (and|,) (there|in-total|altogether) are|is # * (in-total|altogether) how many * (are-there|are-they)").into_iter().find(|c| c[2].contains(':') && plain(c[3]) && [0, 1, 4, 5].iter().all(|k| !c[*k].contains(' ')))?;
    let (a, b) = c[2].split_once(':').filter(|(a, b)| plain(a) && plain(b))?;
    // If the 40 were boys, the sum would be another
    if c[4] == c[0] || c[4] == c[1] { return None }
    let own = if c[5] == c[0] { a } else if c[5] == c[1] { b } else { return None };
    Some((format!("{}*{own}/({a} + {b})", c[3]), Some(format!("{a} + {b} parts in all, and {own} of them are {}", c[5]))))
}
/// "Two sides of a right triangle are 6 and 8. What is the third?" The longest side may be the 8 or the one that is missing.
fn third(t: &str) -> Option<Pair> {
    let c = fits(t, "(if) (the) 2|two sides of a right|right-angled triangle are|have|measure (length|lengths) # and # what|how-long is the third|other|missing|last (side|one)").into_iter().next()?;
    let (m, n) = (c[0], c[1]);
    let (a, b, u) = (bare(m), bare(n), n[bare(n).len()..].trim());
    if !plain(&a) || !plain(&b) || !matches!(m[a.len()..].trim(), x if x.is_empty() || x == u) || a == b { return None }
    let (s, l) = if a.parse::<f64>().ok()? < b.parse::<f64>().ok()? { (&a, &b) } else { (&b, &a) };
    let put = |x: String| if u.is_empty() { x } else { format!("Quantity[{x}, \"{u}\"]") };
    Some((format!("{{\"if both are at the right angle\" -> {}, \"if {l} is the longest side\" -> {}}}", put(format!("Sqrt[{s}^2 + {l}^2]")), put(format!("Sqrt[{l}^2 - {s}^2]"))), Some("The question leaves open which of the sides is the longest, so both are answered".into())))
}
/// The readers that account for every word and every number, asked before all others
pub fn strict(t: &str) -> Option<Pair> {
    crate::change::read(t).or_else(|| crate::plots::read(t)).or_else(|| crate::labels::read(t)).or_else(|| crate::rates::read(t)).or_else(|| { let t = words(&t.to_lowercase()).join(" "); urn(&t).or_else(|| mapped(&t)) })
}
pub fn retold(t: &str) -> Option<Said> {
    if !t.contains(|c: char| c.is_ascii_digit()) { return None }
    if let Some(x) = told(t).or_else(|| crate::change::read(t)) { return Some(x.into()) }
    let whole = t;
    let t = t.replace('=', " = ");
    // "Four people share it"
    retell(&t).or_else(|| Some(crate::story::digits(&t)).filter(|d| *d != t).and_then(|d| retell(&d))).or_else(|| crate::labels::read(whole).or_else(|| crate::plots::read(whole)).or_else(|| crate::rates::read(whole)).map(Said::from))
}
fn retell(t: &str) -> Option<Said> {
    if let Some(x) = steady(t) { return Some(x.into()) }
    let t = words(t).join(" ");
    grows(&t).or_else(|| urn(&t)).or_else(|| bill(&t)).or_else(|| change(&t)).or_else(|| parted(&t)).or_else(|| mapped(&t)).or_else(|| third(&t)).or_else(|| work(&t)).map(Said::from).or_else(|| TOLD.iter().find_map(|(p, to, note)| {
        let digits = |x: &str| x.starts_with(|c: char| c.is_ascii_digit());
        fits(&t, p).into_iter().filter(|c| p.split(' ').filter(|x| x.contains(['#', '*'])).zip(c.iter()).all(|(x, v)| if x.contains('#') { digits(v) && v.split(' ').count() < 5 } else { !digits(v) && v.split(' ').count() < 5 && !has_word(v, &["not", "without", "except"]) })).find_map(|c| {
        // "1.75 per litre" and "40 litres" have to speak of one measure
        if *to == "$2 * $5" {
            let one = |x: &str| x.trim_end_matches('s').to_string();
            if one(c[2]) != one(c[4]) && quod_area::unit::unit(c[2]).zip(quod_area::unit::unit(c[4])).is_none_or(|(a, b)| a.dim != b.dim || a.factor != b.factor) { return None }
            return Some((format!("{} * {}", bare(c[1]), bare(c[3])), Some(format!("{} for each {}", c[1], one(c[2])))));
        }
        if to.is_empty() {
            let of = t.rsplit(' ').next()?;
            let n = match of { "hour" => 60, "day" => 1440, "week" => 10080, _ => return None };
            return Some((format!("{} * {n}", bare(c[1])), Some(format!("A {of} has {n} minutes, and it is taken to go on in the same way"))));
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
            _ if *to == "$1 * ($3) / ($2)" && (unit(1) != unit(2) || quod_area::unit::unit(unit(1)).is_none() || !matches!(unit(0), "" | "euros" | "dollars" | "pounds")) => return None,
            _ if *to == "$3 * ($4) / ($2)" && (unit(1).is_empty() || one(1) != one(3) || kind(unit(2)) != Some('s')) => return None,
            _ if *to == "$3 * $2n" && (!plain(c[2]) || c[0].trim_end_matches('s') != c[3].trim_end_matches('s') || c[1].contains('%') || !matches!(unit(1), "" | "euros" | "dollars" | "pounds")) => return None,
            _ if *to == "$2 * ($3) / ($1)" && [0, 1, 2].iter().any(|k| kind(unit(*k)) != Some('m')) => return None,
            _ if *to == "$1 / ($2)" && p.contains("pieces") && [0, 1].iter().any(|k| kind(unit(*k)) != Some('m')) => return None,
            _ if matches!(*to, "$1 - $2" | "$1 + $2") && !(plain(c[0]) && plain(c[1])) => return None,
            _ if to.starts_with("Quantity[Pi*$1n*$2n/60") && kind(unit(0)) != Some('m') => return None,
            _ if to.starts_with("$3 / ($1) * $2") && !(one(0) == one(2) && kind(unit(1)) == Some('m')) => return None,
            _ if to.starts_with("Ceiling[($3n") => {
                let n: Vec<f64> = [0, 1, 2].iter().map(|k| bare(c[*k]).parse().ok()).collect::<Option<_>>()?;
                if n[0] <= n[1] || n[2] <= n[0] || unit(0) != unit(1) || unit(1) != unit(2) { return None }
            }
            _ if to.starts_with("Ceiling[$3n") && !matches!(unit(1), "pages") => return None,
            _ if to.starts_with("($1n - $2n)") && bare(c[1]).parse::<f64>().ok()? > bare(c[0]).parse::<f64>().ok()? => return None,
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
        }).map(|s: Pair| Said::from(s).by("told", p))
    }))
}

#[cfg(test)]
mod tests {
    use super::*;
    /// A story with any word left out, or cut off anywhere, is still only text: no reader may break on it
    #[test]
    fn a_story_with_a_hole_breaks_nothing() {
        let rows = include_str!("../../../tests/stories.tsv");
        let mut n = 0;
        for q in rows.lines().filter(|l| !l.starts_with('#')).filter_map(|l| l.split('\t').find(|x| x.contains(' '))) {
            let w: Vec<&str> = q.split(' ').collect();
            for k in 0..w.len() {
                for t in [[&w[..k], &w[k + 1..]].concat().join(" "), w[..k].join(" "), w[k..].join(" ")] {
                    strict(&t);
                    crate::said::claimed(&t);
                    crate::late::early(&t);
                    crate::rates::unbegun(&t);
                    n += 1;
                }
            }
        }
        assert!(n > 3000, "{n}");
    }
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
            ("A shadow of a tree is 12 m long while a 1.8 m man has a shadow of 2.4 m. How tall is the tree?", "12 m * (1.8 m) / (2.4 m)"), ("In a class of 30 students 18 play football and 15 play tennis and 6 play both. How many play neither?", "30 - (18 + 15 - 6)"),
            ("a tank of 100 L fills with 5 L/min and loses 2 L/min, when is it full", "100 L / (5 L/min - 2 L/min)"), ("A cyclist rides 45 km in 2.5 hours. What is his speed in m/s?", "45 km / (2.5 hours) in m/s"), ("a tank with 200 l loses 5 l per minute. when is it empty", "200 l / (5 l / (1 minute))"), ("a wheel with 70 cm diameter turns 500 times. how far does it go", "Quantity[N[Pi*70*500], \"cm\"]"),
            ("I buy 3 apples at 0.50 each and 2 pears at 0.80 each. What do I pay?", "3*0.50 + 2*0.80"), ("Coffee costs 2.40 and a bun 1.80. How much do 3 coffees and 2 buns cost?", "3*2.40 + 2*1.80"), ("if 4 kg of potatoes cost 5.20 how much do 7 kg cost", "5.20 * (7 kg) / (4 kg)"),
            ("Two cars start from the same place and drive in opposite directions at 60 and 80 km/h. How far apart are they after 2 hours?", "(60 km/h + 80 km/h) * (2 hours) in km"), ("A train is 200 m long and goes 72 km/h. How long does it take to cross a bridge of 400 m?", "(200 m + 400 m) / (72 km/h) in s"),
            ("my heart beats 72 times per minute how many times in a day", "72 * 1440"), ("i pay 15 for 3 kg how much is 5 kg", "15 * (5 kg) / (3 kg)"), ("the ratio of boys to girls is 3:5 and there are 40 children how many boys", "40*3/(3 + 5)"),
            ("two sides of a right triangle are 6 and 8 what is the third", "{\"if both are at the right angle\" -> Sqrt[6^2 + 8^2], \"if 8 is the longest side\" -> Sqrt[8^2 - 6^2]}"), ("A plant is 12 cm tall and grows 3 cm a week. How tall is it after 5 weeks?", "12 cm + 5 * (3 cm)"), ("A candle is 20 cm long and burns 2 cm per hour. How long is it after 3 hours?", "20 cm - 3 * (2 cm)"), ("A candle is 20 cm long and burns 2 cm per hour. When is it burnt down?", "20 cm / (2 cm) * (1 hour)"),
            ("A worker earns 15 an hour. How much does he earn in 38 hours?", "15 * 38"), ("Tom runs 5 km in 25 minutes. How long does he need for 8 km?", "25 minutes * (8 km) / (5 km)"), ("A ticket costs 8 euros. How much do 5 tickets cost?", "5 * 8"), ("A cake costs 18. Four people share it. What does each pay?", "18/4"),
            ("Scale 1:50000, 4 cm on the map, how many km?", "4 cm * 50000 in km"), ("On a map 1 cm is 5 km. How far is 7.5 cm?", "5 km * (7.5 cm) / (1 cm)"), ("The temperature was 5 degrees and fell by 8 degrees. What is it now?", "5 - 8"), ("Emma reads 25 pages a day. Her book has 340 pages. How many days does she need?", "Ceiling[340/25]"), ("A car uses 6 litres per 100 km. How far can it go with 45 litres?", "45 litres / (6 litres) * 100 km"), ("Peter earns 2400 a month and spends 35% on rent. How much is the rent?", "35% of 2400"),
            ("a snail climbs 3 m by day and slips 2 m at night. how many days to climb a 10 m wall", "Ceiling[(10 - 3)/(3 - 2)] + 1"), ("A shop sells pens at 1.20 and pads at 3.50. Lea buys 4 pens and 2 pads and pays with 20. How much change does she get?", "20 - (4*1.20 + 2*3.50)"), ("In a survey 45 of 180 people like tea. What percent is that?", "45 as a percentage of 180"),
            ("sound travels 343 m/s. how far in 5 seconds", "343 m/s * (5 seconds)"), ("Three brothers share 120 euros in the ratio 1:2:3. How much does each get?", "divide 120 in the ratio 1:2:3"),
            ("Anna paints a room in 4 hours and Ben in 6 hours. How long do they take together?", "1/(1/(4 hours) + 1/(6 hours))"), ("The population of a town grew from 12000 to 15000 in 5 years. What is the yearly growth rate?", "annual growth rate from 12000 to 15000 in 5 years"),
        ] {
            assert_eq!(retold(q).map(|x| x.text).as_deref(), Some(a), "{q}");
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
