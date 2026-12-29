//! Stories of the kinds that stand in every schoolbook: a field and its hectares, a pool and its litres, tiles for a floor, a loan, a
//! mixture. Each is a row: how it is told, what is asked, and the question that is known. In a row
//!
//! - `<m>` is an amount of this kind: metres, `s` seconds, `w` weight, `a` area, `l` litres, `p` per cent, `e` money, `n` a plain or a
//!   counted number, `o` ohm, `A` ampere, `Q` ampere hours, `W` watt, `f` a fraction, `r` a scale such as 1:43, `t` a time of day,
//!   `d` degrees;
//! - `*` is a name of up to four plain words, `(a|b)` may be missing, `a-b` are two words.
//!
//! Sentences may be told in any order. Every word has to be in the row: one more may change the answer.
use crate::rates::{money, name, one, split, tokens, Amount, Kind, Tok};
use crate::story::digits;
use crate::teller::Said;
use quod_area::unit;
use quod_num::Rat;

struct Plot {
    /// The sentences, with a point between them
    told: &'static str,
    /// What may be asked, the question to put instead, and what goes without saying. `$1` is the first amount, `$1n` its number
    /// alone, `$1u` its unit
    asks: &'static [(&'static str, &'static str, &'static str)],
}
const ALL: &str = "Nothing is added for what breaks or is cut off";
const FIELD: &[(&str, &str, &str)] = &[
    ("how many hectares|ha (is|are|does) (that|it|this) (have)", "$1 * $2 in hectares", ""), ("how many acres (is|are|does) (that|it|this) (have)", "$1 * $2 in acres", ""),
    ("how many square-metres|square-meters|m2 (is|are|does) (that|it|this) (have)", "$1 * $2 in m^2", ""), ("how many square-metres|square-meters|m2 (of) carpet|flooring|laminate|parquet|lawn|turf|tiles|plaster|wallpaper (do|does|are) (i|we|he|she|needed) (need) (for) (it)", "$1 * $2 in m^2", ALL),
    ("what|how-large|how-big is (its|the) (area|it) (of) (the|it) (*)", "$1 * $2", ""), ("how much|many (metres|meters|m) (of) (fence|fencing|edging|skirting|border|ribbon|tape) (do|does|is|are) (i|we|he|she) (need|needed) (to) (go) (all) (the-way) (around|round|for) (it)", "2 * ($1 + $2)", "This is the way all around, without a gate or a door"),
    ("what is (its|the) perimeter (of) (the|it) (*)", "2 * ($1 + $2)", ""), ("how long is the fence|border (around) (it)", "2 * ($1 + $2)", "This is the way all around, without a gate"), ("how long is (its|the) diagonal", "Quantity[N[Sqrt[$1n^2 + $2n^2]], \"$1u\"]", ""),
];
const BOX: &[(&str, &str, &str)] = &[
    ("how many|much litres|liters|l|water (of) (water) (does|do|can|are|fit|fits|will|is) (it|there|needed|in|the) (*) (hold|take|contain|have|in|needed|fit|need) (in) (it|them) (to) (fill) (it)", "$1 * $2 * $3 in litres", "Filled up to the edge"),
    ("how many cubic-metres|cubic-meters|m3 (of) (water|sand|earth|concrete|air) (does|do|can|are|fit|fits|will|is) (it|that|this|there|needed|in) (hold|take|contain|have|in|needed|fit|need) (it)", "$1 * $2 * $3 in m^3", ""),
    ("what is (its|the) volume (of) (it|the) (*)", "$1 * $2 * $3", ""),
];
const PERCENT: &[(&str, &str, &str)] = &[
    ("(by) what|how-many|how-much (percent|percentage|%) did|has|does|was (it|the|its) (price|cost|number|value) (drop|fall|rise|increase|decrease|grow|change|go-up|go-down|risen|fallen|dropped|gone-up|gone-down|shrink|reduced|raised) (in) (percent|percentage|%)", "percent change from $1n to $2n", ""),
    ("what is (that|the|this) (increase|decrease|growth|drop|rise|change|discount|reduction|loss|gain) (in|as) (a) (percent|percentage|%)", "percent change from $1n to $2n", ""),
    ("how many|much percent|% (more|less|fewer|cheaper|is|was|did) (is) (that|it|the) (increase|drop|rise|discount|change|fall) (more|less|cheaper)", "percent change from $1n to $2n", ""),
];
const PARALLEL: &[(&str, &str, &str)] = &[("what|find|calculate (is) (the) (total|combined|equivalent|overall) resistance (together|in-total) (of) (them|both)", "$2, $3 in parallel", "")];
const SERIES: &[(&str, &str, &str)] = &[("what|find|calculate (is) (the) (total|combined|equivalent|overall) resistance (together|in-total) (of) (them|both)", "$2, $3 in series", "")];
const FREE: &str = "Without the drag of the air, and without the time that the sound needs to come up";
const PLOTS: &[Plot] = &[
    Plot { told: "(a|the|my|our) * is <m> long and <m> wide", asks: FIELD },
    Plot { told: "(a|the|my|our) * is <m> long , <m> wide", asks: FIELD },
    Plot { told: "(a|the|my|our) * is|measures|has <m> by|x <m>", asks: FIELD },
    Plot { told: "(a|the|my|our) * is <m> long (,) (and) <m> wide (,) and <m> deep|high|tall", asks: BOX },
    Plot { told: "(a|the|my|our) * is|measures|has <m> by|x <m> by|x <m>", asks: BOX },
    Plot { told: "(a|the|my|our) (*) floor|room|terrace|patio|wall|bathroom|kitchen (floor) is|measures <m> (long) by|x|and <m> (wide|high) . (a|the|1|each|one) tile|tiles|slab|slabs (is|are|measure|measures) <m> by|x <m> (each)", asks: &[("how many (tiles|slabs|of-them) (do|does|are) (i|we|he|she|needed) (need)", "$1 * $2 / ($3 * $4)", ALL)] },
    Plot { told: "(a|the|my|our) wall is|measures <m> long|wide|by|x (and) <m> (high) . <l> (of) (paint) covers|is-enough-for|does|paints <a>", asks: &[
        ("how many litres|liters (of) (paint) (do|does|are) (i|we|he|she|needed) (need) (for) (1|one) (coat)", "$1 * $2 / ($4) * ($3) in litres", "One coat, without doors and windows"),
        ("how much paint (do|does|is) (i|we|he|she|needed) (need) (for) (1|one) (coat)", "$1 * $2 / ($4) * ($3) in litres", "One coat, without doors and windows"),
        ("how many|much litres|liters|paint (of) (paint) (do|does|are) (i|we|he|she|needed) (need) for <n>", "$1 * $2 / ($4) * ($3) * $5 in litres", "Without doors and windows"),
    ] },
    // ---------- per cent and money ----------
    Plot { told: "(a|the|my|our) * cost|costs|was|weighed|had <n> (*) (and|but) (it) now (it) costs|is|has|weighs <n> (*)", asks: PERCENT },
    Plot { told: "(a|the|my|our) * cost|costs|was|weighed|had <e> (and|but) (it) now (it) costs|is|has|weighs <e>", asks: PERCENT },
    Plot { told: "(a|the|my|our) (price) (of) * went-up|went-down|rose|fell|dropped|increased|decreased|grew|sank from <e> to <e>", asks: PERCENT },
    Plot { told: "(a|the|my|our) (*) rent|price|salary|wage|bill|fee|cost|income|pay (of) (*) is|was|costs <e> . it|the-rent|the-price goes-up|rises|increases|went-up|rose|increased|is-raised|is-increased by <p>", asks: &[("what|how-much|how-high is|does (it) (the) (new) (rent|price|salary|wage|bill|fee|cost|income|pay|it|now) (now|cost|be)", "$1 plus $2", "The per cent are of what it was before")] },
    Plot { told: "(a|the|my|our) (*) rent|price|salary|wage|bill|fee|cost|income|pay (of) (*) is|was|costs <e> . it|the-rent|the-price goes-down|falls|drops|decreases|went-down|fell|dropped|decreased|is-lowered|is-cut|is-reduced by <p>", asks: &[("what|how-much|how-high is|does (it) (the) (new) (rent|price|salary|wage|bill|fee|cost|income|pay|it|now) (now|cost|be)", "$2 off $1", "The per cent are of what it was before")] },
    Plot { told: "(a|the|i|we|he|she) * buys|bought|buy (a|an|the) (*) (for|at) <e> and (he|she|it) sells|sold|sell (it|them) (for|at) <e>", asks: &[
        ("what is (the|his|her|its) markup (in|as) (a) (percent|percentage|%)", "($2n - $1n)/($1n) as a percentage", "The markup is counted from the price that was paid"), ("what is (the|his|her|its) (profit) margin (in|as) (a) (percent|percentage|%)", "($2n - $1n)/($2n) as a percentage", "The margin is counted from the price that it is sold for"),
        ("what is (the|his|her|its) profit in|as (a) percent|percentage|%", "{\"of what was paid\" -> 100*($2n - $1n)/($1n) \"%\", \"of the selling price\" -> 100*($2n - $1n)/($2n) \"%\"}", "The question does not say of what, so both are here"),
        ("what|how-much is|profit|does (the|his|her|its) (does) (profit|he|she|it) (make|is-that|gain|earn)", "$2 - $1", "What it is sold for less what was paid"),
    ] },
    Plot { told: "(a|an|the) * gets|earns|receives|has <p> (of) commission|provision (on) (all) (his|her|the) (sales|what-he-sells|what-she-sells) . (he|she|it) sells|sold (goods|things|cars|houses|products|a|an|the) (house|car|flat) (for|worth|at) <e>", asks: &[("how much (commission|money) (does|did|will|is) (he|she|it|the) (commission|get|earn|receive|that) (get|earn|receive|for-it)", "$1 of $2n", ""), ("what is (his|her|the) commission", "$1 of $2n", "")] },
    Plot { told: "(a|the|my) loan|mortgage|credit of <e> (at|with|has) <p> (interest) (a|per) (year) (runs|over|for|is-paid-back|repaid) (for|over|in) <s>", asks: &[("what|how-much|how-high is (the) (monthly) (payment|rate|instalment|installment) (a|per) (month)", "monthly payment on a loan of $1n at $2 for $3", "")] },
    Plot { told: "(a|the) (sum) (of) <e> earns|gets|has|brings <p> (interest) (a|per) <s>", asks: &[("how much|many (money) (is|do|does|will|are) (there|it|i|we|be) (have) (there|be|grow-to) after|in <s>", "compound interest on $1n at $2 for $4", "")] },
    Plot { told: "(a|the|my) garden|yard|lawn|field|plot|park (of) (is) <m> by|x <m> (.) (and) (it) (has|with|contains) (a|the) pond|patio|shed|house|terrace|pool (of) (is) (that) (is) <m> by|x <m> (in) (it)", asks: &[("how much|many (square-metres|m2) (of) (lawn|grass|garden|land|area) is|are (left|over|there) (over)", "$1 * $2 - $3 * $4 in m^2", ""), ("(how) (much|what) (big) (is) (the) (area) (of) (the) lawn|rest", "$1 * $2 - $3 * $4 in m^2", "")] },
    Plot { told: "(a|the|my) * is|was|gets (reduced|discounted|lowered) (by) <p> (off) and (then) (by) (another|again|a-further|further) <p>", asks: &[("(how-much|what|how-high|how-many) (percent) is (the) (total|whole|combined|overall) (discount|reduction) (in-total|altogether) (in-percent)", "(1 - (1 - $1n/100)*(1 - $2n/100)) as a percentage", "The second discount is taken off the lower price, so the two do not simply add up")] },
    Plot { told: "<n> cost|costs|for|are <e> , (and|but) <n> cost|costs|for|are <e>", asks: &[("which|what (one|pack|offer) is (the) (cheaper|better|cheapest) (deal|value|offer|buy) (per) (*)", "which is cheaper $1 for $2n or $3 for $4n", "")] },
    Plot { told: "i|we (see) (a|the) lightning|flash (and|then) (i) hear (the|a) thunder <s> later|after", asks: &[("how far (away) is|was (the|it) (storm|thunderstorm|lightning) (away)", "343.2 m/s * $1", "Sound travels 343.2 m in a second, in dry air of 20 degrees. The light was taken to arrive at once")] },
    Plot { told: "(in) (an|the|a) (election|vote|poll) (,) <n> (voted|votes|were|are) for * and <n> (voted|votes|were|are) for *", asks: &[("what|which percent|percentage|%|share (of) (the) (votes) did|has|is|was (for) * (get|got|have)", "share", ""), ("what|which percent|percentage|% (of) (them|the-people|the-voters) voted (for) *", "share", "")] },
    Plot { told: "(a|1) (pack|box|bag|bottle) (of|with) <x> costs|cost|is|for <e> (,) and|but (a|1) (pack|box|bag|bottle|1|one) (of|with) <x> costs|cost|is|for <e>", asks: &[("which|what (one|pack|box|bag|offer|bottle) is (the) (cheaper|better|best) (deal|value|offer|buy) (per) (*)", "which is cheaper $1 for $2n or $3 for $4n", "")] },
    // ---------- counting ----------
    Plot { told: "(a|the|an) * carries|has|holds|contains|lifts <n> with|of|weighing|at <w> each", asks: &[("how much|heavy|what (weight|is|are) (is|the) (that|they|it|load|total|total-weight) (weigh) (in-total|together|altogether|in-all)", "$1n * $2", "")] },
    Plot { told: "(a|the|my|an) * has|with <n> with|of <n> each . <n> (*) (were|are|have-been) (already) sold|taken|empty|broken|missing|eaten|gone|booked|occupied|used", asks: &[("how many (*) are|is (still) (free|left|not-sold|unsold|available|there|good|not-taken) (left)", "seats", "")] },
    Plot { told: "(a|the|my) * has|is-cut-into|is-divided-into <n> . <n> eat|take|ate|took|get|got <n> each (of) (it|them)", asks: SLICES },
    Plot { told: "(a|the|my) * has|is-cut-into|is-divided-into <n> . <n> each eat|take|ate|took|get|got <n> (of) (it|them)", asks: SLICES },
    Plot { told: "(a|1|the) coin is thrown|tossed|flipped <n>", asks: &[("what is the chance|probability|odds (of|for|to|that) (get|getting|having|there-are) (exactly) <n>", "probability of $2n heads in $1n flips", "Heads and tails are equally likely")] },
    Plot { told: "(a|the) (*) tank|barrel|bottle|bucket|pool|cistern is <f> full . (after|when) (adding|i|you|he) (add|pour|pour-in) <l> (are|more|is) (added) (,) it is <f> full", asks: &[("how much|many (litres|liters|water) does the|it (*) (hold|take|contain)", "$2 / ($3n - $1n)", "What was added is the difference of the two parts"), ("how large|big is the * (when) (full)", "$2 / ($3n - $1n)", "What was added is the difference of the two parts")] },
    Plot { told: "(a|the|my|his) * is <n> (years-old|years|old) and (his|her|the|my) * is <n> (years-old|years|old)", asks: &[("how old was (the|my|his|her) * when (the|my|his|her) * was born", "born", ""), ("in how many years will (the|my|his|her) * be <x> as old as (the|my|his|her) *", "ages", "")] },
    Plot { told: "(there) (are) <s> in <s>", asks: &[("how many weeks (is|are) (that|there|it)", "$1 in weeks", "")] },
    // ---------- one thing told, one asked ----------
    Plot { told: "(a|the|my) * charges|costs|is|takes <e> (basic|flat) (fee) plus|and (then) <e> (for) per <x> (more)", asks: &[("(how-much|what) (is|does|do|for|would) (a|the) <x> (*) (cost)", "fare", ""), ("how much|what does|do|is|will (a|the) (*) (of) <x> (cost)", "fare", "")] },
    Plot { told: "<n> share|split (a|the) (*) bill|cost|costs|price|prize|win|check (of) <e> (equally|evenly)", asks: &[("(how-much|what) (does|do|must|should|will) each (one|person) (of) (them) (has|have) (to) pay|get|gets|pays (*)", "$2n $2u / $1n", "Everybody has the same part")] },
    Plot { told: "(a|the|my) cube has|with (a) volume (of) <l>", asks: &[("how long is|are (one|each|an|the|its|1) edge|side|edges|sides", "Quantity[$1n^(1/3), \"$1k\"]", "")] },
    Plot { told: "(there) (are) <n> and <n> (are) in|on (a|the|my|our) *", asks: &[("(what|how-many|which|how-much) percent|percentage|% (of) (the|them) (*) are|is *", "part", ""), ("what|which fraction|share|part (of) (the|them) (*) are|is *", "part", "")] },
    Plot { told: "<n> (out) of (the|our|my) <n> are|is|were empty|full|free|*", asks: &[("what|which fraction|part|share (is|are) (that|it|this)", "$1n/$2n", ""), ("(what|how-many|which) percent|percentage|% (is|are) (that|it|this)", "($1n/$2n) as a percentage", "")] },
    Plot { told: "<f> of a|my number is <n>", asks: &[("what is the|my number|it", "solve ($1n)*n = $2n", "n is the number")] },
    Plot { told: "<f> of (my|the|his|her|our) <n> are|have gone|lost|missing|broken|eaten|sold|away|used", asks: &[("how many (*) are|do|have (i|we|he|she|there) (left|remain|have) (left)", "$2n * (1 - $1n)", "")] },
    Plot { told: "(a|an|one|1) * costs|is <e>", asks: &[("how many (*) can|could i|we|you|he|she (buy|get|afford) (for|with) <e>", "buy", "")] },
    Plot { told: "(the) sound travels|moves|goes (at) <m> per <s> . the thunder|sound|bang (comes|is-heard|arrives) <s> after|later (than) (the) lightning|flash", asks: &[("how far (away) is|was (the|it) (storm|thunderstorm|lightning) (away)", "$1 / ($2) * ($3)", "The light was taken to arrive at once")] },
    Plot { told: "(a|the|my) (*) <W> (*) burns|runs|is-on|works (for) <s>", asks: &[("how much energy|electricity (does|is) (it|that) (use|need|consume)", "$1 * $2 in kWh", ""), ("how many kwh (does|is) (it|that) (use|need|consume)", "$1 * $2 in kWh", "")] },
    Plot { told: "(a|the|my) battery of|with <Q> is charged with|at <A>", asks: &[("how long does|will it|this take", "$1 / ($2) in hours", "Without what is lost while it charges")] },
    Plot { told: "(a|the|my) <V> (battery|source|supply) drives|sends|pushes (a) (current) (of) <A> through (a|the) *", asks: &[("(what|how-large) is (its|the) resistance (of) (the) (*)", "$1 / ($2) in ohm", ""), ("what is (its|the) power (of) (the) (*)", "$1 * $2 in W", "")] },
    Plot { told: "(on|in) a|the|my map (at|of|with) (a|the) (scale) (of) <r> <n> (*) are <m> apart", asks: &[("how far|long (away|apart) is|are (that|it|they|the-distance) (apart|from-each-other) (in-reality|really|in-nature|in-real-life)", "$3 * $1n in km", "On the map everything is $1n times smaller")] },
    Plot { told: "(a|one|each|1) * (of) (*) covers <a>", asks: &[("how many (*) do|does (i|we) need (for|to) (cover) (a|the) (*) (of) <a>", "cover", "")] },
    Plot { told: "(a|the|our|my) population|town|city|village|country (of) (has|with) <n> (inhabitants) (and) grows|increases|shrinks|decreases|falls (by|at) <p> (a|per|each|every) <s>", asks: &[("how big|large|many (people|inhabitants) (is|are|will) (it|there) (be|live) (there|in|after) (it) (after|in) <s>", "compound", "")] },
    Plot { told: "(a|the) triangle has (the) sides (of|with) <x> , <x> , <x>", asks: &[("(what|how-large|how-big) is (its|the) area", "heron", "")] },
    Plot { told: "(a|the) triangle has (the) sides (of|with) <x> , <x> and <x>", asks: &[("(what|how-large|how-big) is (its|the) area", "heron", "")] },
    Plot { told: "(there) (are) <n> (take-part) (run|compete) in a|the race|competition|final|contest", asks: &[("(in) how many (different) ways can (the) first <n> be taken|filled|won|awarded", "places", ""), ("(in) how many (different) ways can <n> be awarded|given|won", "places", "")] },
    Plot { told: "(a|the|my|our) * leaves|starts|departs|begins (at) <t> and|it flies|drives|takes|travels|lasts|runs (for) <s>", asks: &[("when|what (time) does|will|is it|he|she|the-plane|the-train|the-bus (land|arrive|end|over|there|get-there|be-there)", "$2 after $1", "")] },
    Plot { told: "(a|an|the) * costs|cost|is|are <e> and (a|an|the) * costs|cost|is|are <e>", asks: &[("how much|what do|does|is|are (they|both|it|the-two) (cost) (together|altogether|in-total) (cost)", "both", "")] },
    Plot { told: "(a|the|my) rope|board|plank|ribbon|wire|pipe|string|cable|stick is <m> long . i cut (off) <n> of <m> (each) (off)", asks: &[("how much|long|many is|are (left|remaining|over|the-rest)", "$1 - $2n * $3", "")] },
    Plot { told: "(the) scale of (a|the|my) plan|map|drawing is <r> . (a|the) (*) is <m> long|wide|high|tall (on-it|on-the-plan|there)", asks: &[("how long|wide|high|tall is it|that (really|in-reality)", "$2 * $1n in m", "On paper everything is $1n times smaller")] },
    Plot { told: "(a|the|my) lift|elevator|boat|truck|van|trailer|bridge carries|holds|bears|takes (up-to) <w>", asks: &[("how many (*) of|weighing|with <w> (each) can|may (ride|fit|go|be|stand) (in|on) (it)", "load", "")] },
    Plot { told: "(water) flows|runs (in) (at) <x> per <s> into|in a|the <x>", asks: &[("how long (does|will) (it|until|till) (take|is) (it|until|till) (is|it) (full|fill)", "($3) / ($1) * ($2)", "The same flow was taken all the time")] },
    Plot { told: "(the) perimeter of a|the|my square is <m>", asks: &[("how big|large is (its|the) area", "($1)^2 / 16", "A side is a quarter of the perimeter"), ("what is (its|the) area", "($1)^2 / 16", "A side is a quarter of the perimeter")] },
    Plot { told: "(a|the|one) * is filled by <n> in <s> and <s>", asks: &[("how long do|does|will (it|both|they|the-two) take (both|them) together", "pipes", "What each of them fills in that time was added")] },
    Plot { told: "(a|the|my) (*) garage|car-park|locker|bike|boat|scooter charges|costs|takes <e> for (the) first hour and <e> for each|every additional|further|extra|other|more hour", asks: &[("what|how-much do|must|does|will i|we|it|he|she (have-to) (pay|cost) for <s>", "first", "")] },
    Plot { told: "a|some number plus (its|a) half is <n>", asks: &[("(what|which) is (the) (number|it)", "solve n + n/2 = $1n", "n is the number")] },
    Plot { told: "(in) (a|the|my) class|group|team|choir|club of|with <n> (there) (are) <n> as many * as *", asks: &[("how many * are (there|in-it)", "twice", "")] },
    Plot { told: "(a|the|my) (savings) account|bank|loan pays|charges|costs|gives <p> (interest) (a|per) (year) . i|we|he|she put|puts|have|has|borrow|borrows|pay (in|into-it) <e> (in|there|on-it)", asks: &[("how much interest do|does|will i|we|he|she get|pay|earn (in|after|for) (one|1|a) year", "$2n $2u * ($1n/100)", "")] },
    Plot { told: "* has|have|had <e> . i|he|she|we buy|buys|bought <n> for|at <e> each", asks: &[("how much (money) (do|does|did|is|has|have) (i|he|she|we) (have|has) (left|over|remaining)", "spent", "")] },
    Plot { told: "(a|the|my) candle is <m> long|high|tall . after <s> it is <m> long|high|tall", asks: &[("how long does|will it|the-candle burn (in-total|altogether|in-all)", "candle", "")] },
    Plot { told: "(a|the|my) (*) tank|barrel|bottle|bucket|pool|cistern|jug holds|has|takes <l> and (it) is <f> full", asks: &[("how much|many (litres|liters|water|gallons) (is|are) (there) in (it|the-tank)", "$2n * $1", "")] },
    Plot { told: "(a|the|my) (*) wire|rope|string|stick|fence of|with <m> (length) is bent|formed|made|turned|laid into|to a square", asks: &[("how long is (one|1|a|each|every) side", "$1 / 4", "The four sides are equal")] },
    Plot { told: "(a|an|one) angle of|in a|the triangle is|has <d> and another|the-second|the-other (one) (is|has) <d>", asks: &[("how big|large is the third (one|angle)", "Quantity[180 - $1n - $2n, \"degrees\"]", "The angles of a triangle add up to 180 degrees")] },
    // ---------- time, ways and maps ----------
    Plot { told: "(a|the) train is <m> long and drives|goes|travels|moves|runs (at) <m> per <s>", asks: &[("how long does it take|need to pass (by) (a|the) signal|pole|post|mast|tree|sign|person|man|woman", "($1) / ($2) * ($3) in s", "The place it passes has no length, so the train goes its own length")] },
    Plot { told: "(a|the|my) * needs|takes|has-to-bake|bakes (for) <s> (at) <d> (in-the-oven) . it|the-cake goes|went|is-put (in|into) (the) (oven) at <t>", asks: &[("when is it done|ready|finished", "$1 after $3", "")] },
    Plot { told: "(the) sound travels|moves|goes (at) <m> per <s> . i hear (the) thunder|it <s> after (i-see) the flash|lightning", asks: &[("how far (away) is|was (the|it) (storm|thunderstorm|lightning) (away)", "$1 / ($2) * ($3)", "The light was taken to arrive at once")] },
    Plot { told: "(a|the|i) (drop) (a) stone|coin|ball|rock (falls|drops|is-dropped|fell) into|down a well|shaft . (i|you|we) hear (the) splash|it|impact (after) <s> (later)", asks: &[("how deep is (the|it) (well|shaft)", "how far does a stone fall in $1", FREE)] },
    Plot { told: "(a|the|my|on|this) (a|the) map has|with|is|uses (a|the|in|at) scale (of) <r> . <n> (*) are <m> (apart) (on-the-map|on-it)", asks: &[("how far|long (away|apart) is|are (that|it|they|the-distance) (apart|from-each-other) (in-reality|really|in-nature|in-real-life)", "$3 * $1n in km", "On the map everything is $1n times smaller"), ("what is the real distance", "$3 * $1n in km", "On the map everything is $1n times smaller")] },
    Plot { told: "(a|the|my) model (*) is <m> long|high|tall|wide . (the|its|it) (scale) (is|has) (built|made) (in|at) (a) (scale) (of) <r>", asks: &[("how long|high|tall|wide is the real|original (*)", "$1 * $2n in m", "The model is $2n times as small")] },
    Plot { told: "(a|an|the) * casts|has|throws (a) shadow (of|that-is) <m> (long) . (at-the-same-time) (a|an|the) (*) (of) (that-is) <m> (long|high|tall) (*) casts|has|throws (a) shadow (of|that-is) <m> (long)", asks: &[("how high|tall is|was the *", "$1 * ($2) / ($3)", "The sun stands equally high for both, so heights and shadows are in the same ratio")] },
    Plot { told: "the wheel|wheels of a|the|my * has|have (a) diameter (of) <m>", asks: WHEEL },
    Plot { told: "(a|the|my) wheel has (a) diameter (of) <m>", asks: WHEEL },
    Plot { told: "(a|the) square * has|with (an) area (of) <a>", asks: &[("how long|wide is|are (each|a|its|the) side|sides", "Quantity[Sqrt[$1n], \"$1r\"]", ""), ("how long|wide is <n>", "Quantity[Sqrt[$1n], \"$1r\"]", ""), ("what is (its|the) perimeter", "Quantity[4*Sqrt[$1n], \"$1r\"]", "")] },
    Plot { told: "(a|the) rope|board|plank|ribbon|wire|pipe|string|cable|stick|line of|with <m> is cut|divided|split in|into (the|a) ratio (of) <r>", asks: &[("how long is|are (the|each) (2|3|two|three) (pieces|parts|piece|part)", "ratio", "")] },
    // ---------- things that mix and grow ----------
    Plot { told: "(a|the) (*) of|with <l> contains|has|is <p> (*)", asks: &[("how much|many (pure) (*) is|are|does (there|it|in) (in) (it|contain|that)", "$2 of $1", "The per cent were read as a part of the volume")] },
    Plot { told: "(a|the) (*) of|with <w> contains|has|is <p> (*)", asks: &[("how much|many (pure) (*) is|are|does (there|it|in) (in) (it|contain|that)", "$2 of $1", "The per cent were read as a part of the weight")] },
    Plot { told: "(if) (i|we|you) mix|mixes|combine|add <x> of <p> (*) with|and|to <x> of <p> (*)", asks: &[("what|how-many|how-strong|which percentage|percent|concentration|strength|% (is|does|has|will) (the|it|that) (new) (mixture|mix|solution|have|be) (have|be)", "mix", ""), ("what is the (percentage|concentration|strength) (of) (the) (mixture|mix|new) (solution|concentration)", "mix", "")] },
    Plot { told: "(a|an|the|1) * doubles every|per|each|in <s> . (it|there|we) (starts|start|begins|begin|are|were) (with|at|from) <n> (at-the-start|at-first|at-the-beginning)", asks: &[("how many (*) (are|will|is|do) (there|be|we|have) (there|have) after|in <s>", "doubling", "")] },
    // ---------- power ----------
    Plot { told: "(a|the|my) (*) <W> (*) runs|is-on|burns|works|is-used|is-running (for) <s> (a|per) <s>", asks: COST },
    Plot { told: "(a|the|my) * has|uses|needs|takes|draws|of|with <W> (and) (it|is) runs|on|burns|works|is-on|is-used|is-running (for) <s> (a|per) <s>", asks: COST },
    Plot { told: "(a|the|my) (*) battery has|holds|with|of <Q> . (the|my|a|it) (*) draws|uses|needs|takes <A>", asks: &[("how long does|will it|the-battery last", "$1 / ($2) in hours", "All of the charge was taken to be usable")] },
    Plot { told: "<n> of <o> and <o> are|lie|connected (connected) in parallel", asks: PARALLEL },
    Plot { told: "<n> of <o> and <o> are|lie|connected (connected) in series|row|a-row", asks: SERIES },
    // ---------- at work and on the way ----------
    Plot { told: "(with) (a) radius (of|is) <m> , (and) (a) height|depth|length (of|is) <m>", asks: &[("how many|much litres|liters|water (of) (water) (does|do|can|will) (a|the|my) round|cylindrical tank|barrel|drum|pot|pool|vase|container (hold|take|contain)", "volume of a cylinder with radius $1 and height $2 in litres", "Read as an upright cylinder, filled up to the edge")] },
    Plot { told: "(with) (a) diameter (of|is) <m> , (and) (a) height|depth|length (of|is) <m>", asks: &[("how many|much litres|liters|water (of) (water) (does|do|can|will) (a|the|my) round|cylindrical tank|barrel|drum|pot|pool|vase|container (hold|take|contain)", "volume of a cylinder with diameter $1 and height $2 in litres", "Read as an upright cylinder, filled up to the edge")] },
    Plot { told: "(a|the) ladder is <m> long and its|the foot|bottom|base is|stands <m> (away) from the|a wall", asks: LEAN },
    Plot { told: "(a|the) ladder of <m> stands|leans|rests (with) (its|the) foot|bottom|base <m> (away) from the|a wall", asks: LEAN },
    Plot { told: "(a|the|my) roof|slope|road|ramp|path|staircase rises|climbs <m> over|in|on <m>", asks: &[("what|how-steep is (the|its) (it) (pitch|slope|angle) (in) (degrees)", "slope", "The second length was taken level, and not along the slope")] },
    Plot { told: "(a|the|my) (*) <W> (*) runs|is-on|burns|works <s> (a|per) <s>", asks: &[("what|how-much does it|that|this cost in|for|over <s> at|with <e> (per) <x>", "cost", "")] },
    Plot { told: "(the) <n=side> <x> and <x> with (a|an) <d> angle between (them)", asks: THIRD },
    Plot { told: "(the) <n=side> (are) <x> and <x> with (a|an) angle (of) <d> between (them)", asks: THIRD },
    Plot { told: "<n> with <n=db> each", asks: &[("how loud (are|is) (they|it|both|all) (together)", "how loud are $1n machines of $2n db together", "")] },
    Plot { told: "<N> (pull|force|load) (pulls) on (a) (round) (steel) bar|rod|wire|bolt (of) <m> in|thick diameter", asks: &[("(what|how-large|how-high) (is) (the) (tensile) stress (is) (that|it|in-it)", "stress", "")] },
    Plot { told: "(i|we) invest|pay|spend <e> now|today , (and) get|receive|earn <e> and <e> in years <n> to <n>", asks: WORTH },
    Plot { told: "(i|we) invest|pay|spend <e> now|today , (and) get|receive|earn <e> <e> and <e> in years <n> to <n>", asks: WORTH },
    Plot { told: "(i|we) invest|pay|spend <e> now|today , (and) get|receive|earn <e> <e> <e> and <e> in years <n> to <n>", asks: WORTH },
    Plot { told: "(the|our|my) * grew|rose|went-up|increased from <e> to <e> in|over <s>", asks: &[("(what) (is) (the) (average|yearly|annual) growth (rate) (per) <s>", "growth", ""), ("(what) (is|was) (that) (the) (growth) (per) <s>", "growth", "")] },
    Plot { told: "light goes|passes|comes|falls from * into|to * at <d>", asks: &[("(what|how-large) (is) (the) angle (is) (it) (in|inside) (the) *", "bent", "The angles are taken from the upright on the surface")] },
    Plot { told: "<n=coat> , (and) <a> per <l>", asks: &[("how many litres|liters (of) paint (do|does|is|are) (i|we|needed) (need) for <a>", "$4 * $1n / ($2) * ($3) in litres", "Nothing is added for what is left in the tin")] },
    Plot { told: "<m> deep|thick|high , (and) (at) <w> per <l>", asks: &[("how many tonnes (of) (gravel|sand|soil|earth|concrete|mulch) (do|does|is|are) (i|we|needed) (need) for <m> by|x <m>", "$4 * $5 * ($1) * ($2) / ($3) in t", ""), ("how many kg|kilos|kilograms (of) (gravel|sand|soil|earth|concrete|mulch) (do|does|is|are) (i|we|needed) (need) for <m> by|x <m>", "$4 * $5 * ($1) * ($2) / ($3) in kg", "")] },
    Plot { told: "(a|the) (stairs|staircase) (has|have) (a) height (of) <m> with|and <n=step>", asks: STEP },
    Plot { told: "(a|the|my) staircase|stairs is|are|climbs <m> (high) with|and|has|in <n=step>", asks: STEP },
    Plot { told: "(a|the|my) * leaves|starts|departs|begins (at) <t> and arrives|ends|stops|lands (at) <t>", asks: &[("how long|much (time) (is|does|was|will) (the|it|its) (journey|trip|ride|flight|way|shift) (take|last|be)", "from $1 to $2", "Both times were taken on one clock, less than a day apart")] },
    Plot { told: "(a|the) gear|wheel with <n=teeth> (is) driven|turned by (a) (gear|wheel|pinion) (with) <n=teeth> at <n=rpm>", asks: &[("how fast does it|the-gear|the-wheel (turn|rotate|run|go)", "gears with $2n and $1n teeth at $3n rpm", "")] },
    Plot { told: "(a|the|my) (price) (of) * went|goes|was|is up|raised (by) <p> and (then) (it) (went|goes) down|lowered (by) <p>", asks: &[("is it (now) (at) the same (price|as-before)", "100 plus $1 then minus $2", "Starting from 100. The second per cent are of the new price, so 100 again would mean the same price")] },
    Plot { told: "(a|the|my) (price) (of) * went|goes|was|is down|lowered (by) <p> and (then) (it) (went|goes) up|raised (by) <p>", asks: &[("is it (now) (at) the same (price|as-before)", "100 minus $1 then plus $2", "Starting from 100. The second per cent are of the new price, so 100 again would mean the same price")] },
    Plot { told: "(the) half life (is|of) <s> , <x> at (the) start|beginning", asks: &[("how much (*) is left|there (over) after <s>", "$2 with a half life of $1 after $3", "")] },
    Plot { told: "(a|the) disease|illness affects|has|hits <p> (of) (all) (people) , the test catches|finds|detects <p> and is wrong for <p> of (the) healthy (people)", asks: &[("i test|tested positive how likely am|is i (to) (be|have) ill|sick|infected|it", "prevalence $1, sensitivity $2, false positive rate $3", ""), ("how likely am|is i ill|sick|infected after|with (a) positive test", "prevalence $1, sensitivity $2, false positive rate $3", "")] },
];
const LEAN: &[(&str, &str, &str)] = &[("(at) what|which angle does it|the-ladder make|have|form with|to the ground|floor", "ladder", "")];
const THIRD: &[(&str, &str, &str)] = &[("how long is the third|other|missing side", "cosine", ""), ("what is the third|other|missing side", "cosine", "")];
const WORTH: &[(&str, &str, &str)] = &[("(what) (is) (the) npv|net-present-value at|with (an) (interest) (of) <p>", "npv", "")];
const STEP: &[(&str, &str, &str)] = &[("how high|tall is (each|one|a|every) step", "$1 / $2n", "All steps are equally high, and the last one ends at the upper floor")];
const SLICES: &[(&str, &str, &str)] = &[("what|which fraction|part (of) (it|the) (*) is left (over)", "($1n - $2n * $3n)/$1n", "Each of them took that many"), ("how many (*) are left (over)", "$1n - $2n * $3n", "Each of them took that many")];
const WHEEL: &[(&str, &str, &str)] = &[("how far does|will|do|has (it|the-bike|the-wheel) (go|roll|travel|move|gone) in|after|with <n>", "$1 * $2n * 3.14159265 in m", "In one turn it rolls once its circumference, pi times the diameter")];
const COST: &[(&str, &str, &str)] = &[
    ("how much|what does it|that|this (cost) (cost) in|for|over <s> at|with|if <e> (per) <x>", "cost", ""), ("how many kwh (is|does|are) (it|that) (use|need|consume) (in|for|over) <s>", "kwh", ""), ("how much energy|electricity (is|does|are) (it|that) (use|need|consume) (in|for|over) <s>", "kwh", ""),
];

#[derive(Clone, Default)]
struct Got {
    amounts: Vec<Amount>,
    names: Vec<String>,
    /// One of the words of a pattern was that something gets less
    down: bool,
}
/// `<n=step>` is a number of these things and of no others
fn fits(kind: &str, t: &Tok) -> Option<Amount> {
    if let (Tok::Word(w), "r" | "t") = (t, kind) {
        let (a, b) = w.split_once(':')?;
        let whole = |x: &str| !x.is_empty() && x.bytes().all(|c| c.is_ascii_digit());
        let ok = if kind == "t" { whole(a) && whole(b) && b.len() == 2 && a.parse::<u32>().ok()? < 24 && b.parse::<u32>().ok()? < 60 } else { whole(a) && b.split(':').all(|x| whole(&x.replace([',', '.'], ""))) };
        let n = if a == "1" { Rat::parse(&b.replace([',', '.'], "")).unwrap_or(Rat::from(1)) } else { Rat::from(1) };
        return ok.then(|| Amount { n, kind: Kind::Bare, unit: w.clone(), what: String::new() });
    }
    let Tok::Is(a) = t else { return None };
    let kind = match kind.split_once('=') {
        Some((_, thing)) => return (a.kind == Kind::Thing(thing.into())).then(|| a.clone()),
        None => kind.chars().next().unwrap_or('x'),
    };
    let ok = match kind {
        'x' => true,
        'e' => matches!(a.kind, Kind::Money(_) | Kind::Bare),
        // The age of somebody is a number too
        'n' => matches!(a.kind, Kind::Bare | Kind::Thing(_)) || a.unit == "years",
        'f' => matches!(a.kind, Kind::Bare) && a.n < Rat::from(1),
        'p' => a.unit == "%",
        'd' => a.kind == Kind::Thing("degree".into()) || a.kind == Kind::Bare,
        k => a.is(match k { 'm' => "m", 's' => "s", 'w' => "kg", 'a' => "m^2", 'l' => "m^3", 'o' => "ohm", 'A' => "A", 'Q' => "Ah", 'V' => "V", 'W' => "W", 'N' => "N", _ => return None }),
    };
    ok.then(|| a.clone())
}
/// Every way in which all of the text fits the pattern, as far as `left` steps go
fn go(p: &[&str], t: &[Tok], got: &Got, out: &mut Vec<Got>, left: &mut u32) {
    if out.len() > 30 || *left == 0 { return }
    *left -= 1;
    let Some((first, rest)) = p.split_first() else {
        if t.is_empty() { out.push(got.clone()) }
        return;
    };
    let word = |k: usize| if let Some(Tok::Word(w)) = t.get(k) { Some(w.as_str()) } else { None };
    if let Some(k) = first.strip_prefix('<') {
        if let Some(a) = t.first().and_then(|x| fits(k.trim_end_matches('>'), x)) {
            let mut g = got.clone();
            g.amounts.push(a);
            go(rest, &t[1..], &g, out, left);
        }
        return;
    }
    if matches!(*first, "*" | "(*)") {
        if *first == "(*)" { go(rest, t, got, out, left) }
        for n in 1..5 {
            let Some(w) = (0..n).map(word).collect::<Option<Vec<_>>>() else { break };
            if !name(&w) { break }
            let mut g = got.clone();
            g.names.push(w.join(" "));
            go(rest, &t[n..], &g, out, left);
        }
        return;
    }
    let (free, words) = match first.strip_prefix('(') { Some(f) => (true, f.trim_end_matches(')')), None => (false, *first) };
    // One of them may stand there, and where all could be left out the pieces do not come twice
    for alt in words.split('|') {
        let parts = alt.split('-');
        let n = parts.clone().count();
        if parts.enumerate().all(|(k, x)| word(k) == Some(x) || matches!(t.get(k), Some(Tok::Is(a)) if a.kind == Kind::Thing(one(x).into()) && a.n == Rat::from(1)) || matches!((x, t.get(k)), ("1", Some(Tok::Is(a))) if a.kind == Kind::Bare && a.n == Rat::from(1))) {
            if matches!(alt, "shrinks" | "decreases" | "falls") { go(rest, &t[n..], &Got { down: true, ..got.clone() }, out, left) } else { go(rest, &t[n..], got, out, left) }
        }
    }
    if free { go(rest, t, got, out, left) }
}
fn all(p: &str, t: &[Tok], got: &Got) -> Vec<Got> {
    let mut out = vec![];
    go(&p.split_whitespace().collect::<Vec<_>>(), t, got, &mut out, &mut 50_000);
    out
}
/// The orders in which so many sentences can be told
fn orders(n: usize) -> Vec<Vec<usize>> {
    match n { 1 => vec![vec![0]], 2 => vec![vec![0, 1], vec![1, 0]], _ => vec![(0..n).collect()] }
}
/// What is more than a row can say
fn made(what: &str, g: &Got) -> Option<Said> {
    let a = &g.amounts;
    let n = |k: usize| a.get(k).map(Amount::number);
    let same = |x: &str, y: &str| one(x) == one(y);
    match what {
        "born" => {
            let (n, m) = if same(&g.names[0], &g.names[2]) && same(&g.names[1], &g.names[3]) { (0, 1) } else if same(&g.names[1], &g.names[2]) && same(&g.names[0], &g.names[3]) { (1, 0) } else { return None };
            (a[n].n > a[m].n).then(|| (format!("{} - {}", a[n].number(), a[m].number()), None))
        }
        "share" => {
            let k = g.names[..2].iter().position(|n| same(n, &g.names[2]))?;
            Some((format!("{}/({} + {}) as a percentage", n(k)?, n(0)?, n(1)?), Some("Only the votes that are named were counted".into())))
        }
        "fare" => {
            let (fee, each, one, way) = (&a[0], &a[1], &a[2], &a[3]);
            if fee.unit != each.unit || one.kind != way.kind { return None }
            let k = match one.kind { Kind::Of(_) => way.n.clone() * unit::unit(&way.unit)?.factor / (one.n.clone() * unit::unit(&one.unit)?.factor), _ => way.n.clone() / one.n.clone() };
            let run = Amount { n: each.n.clone() * k.clone(), ..each.clone() };
            let show = |a: &Amount| format!("{} {}", a.number(), a.unit).trim_end().to_string();
            Some((format!("{} plus {}", show(fee), show(&run)), Some(format!("{} once, and {} times {}", show(fee), crate::numbers::plain(&k), show(each)))))
        }
        "cover" => {
            let k = a[1].n.clone() * unit::unit(&a[1].unit)?.factor / (a[0].n.clone() * unit::unit(&a[0].unit)?.factor);
            Some((format!("Ceiling[{k}]"), (!k.is_int()).then(|| "The last one is only partly used".into())))
        }
        "compound" => {
            if a[2].unit != a[3].unit && one(&a[2].unit) != one(&a[3].unit) || a[2].n != Rat::from(1) || a[3].n > Rat::from(1000) { return None }
            let sign = if g.down { "-" } else { "+" };
            Some((format!("{}*(1 {sign} {}/100)^{}", n(0)?, n(1)?, n(3)?), Some("The per cents are taken of the new number each time".into())))
        }
        "heron" => {
            let unit = &a[2].unit;
            if a.iter().any(|x| !x.unit.is_empty() && x.unit != *unit) || !a[2].is("m") && !unit.is_empty() { return None }
            let v: Vec<String> = a.iter().map(|x| format!("{} {unit}", x.number()).trim_end().to_string()).collect();
            Some((format!("area of triangle with sides {}", v.join(", ")), None))
        }
        "places" => {
            let (n, k) = (a[0].n.to_i64()?, a[1].n.to_i64()?);
            (0 < k && k <= n && k < 12).then(|| ((0..k).map(|j| (n - j).to_string()).collect::<Vec<_>>().join("*"), Some("Each place goes to somebody else".into())))
        }
        // 2.50 for the first hour and 1.50 for each other one, of which every one begun counts
        "first" => {
            if !matches!(&*a[2].unit, "hour" | "hours" | "h") || a[0].unit != a[1].unit || !a[2].n.is_int() || a[2].n < Rat::from(1) { return None }
            let show = |a: &Amount| format!("{} {}", a.number(), a.unit).trim_end().to_string();
            let rest = Amount { n: a[1].n.clone() * (a[2].n.clone() - Rat::from(1)), ..a[1].clone() };
            Some((format!("{} plus {}", show(&a[0]), show(&rest)), Some(format!("{} once, and {} times {}", show(&a[0]), crate::numbers::plain(&(a[2].n.clone() - Rat::from(1))), show(&a[1])))))
        }
        "pipes" => {
            if a[0].n != Rat::from(2) || !matches!(a[0].kind, Kind::Thing(_)) || a[1].unit != a[2].unit { return None }
            Some((format!("1/(1/{} + 1/{}) * 1 {}", n(1)?, n(2)?, a[2].unit), None))
        }
        // Twice as many: of three equal parts one is the fewer and two are the more
        "twice" => {
            let [many, few, asked] = &g.names[..] else { return None };
            if a[1].kind != Kind::Thing("time".into()) { return None }
            let part = if same(asked, many) { a[1].n.clone() } else if same(asked, few) { Rat::from(1) } else { return None };
            let all = a[1].n.clone() + Rat::from(1);
            Some((format!("{}*({part})/({all})", n(0)?), Some(format!("In {all} equal parts, one part are {few} and the rest are {many}"))))
        }
        // Boxes that are sold are no pencils, and a ticket is a seat
        "seats" => {
            let named = |a: &Amount| if let Kind::Thing(x) = &a.kind { x.clone() } else { String::new() };
            let (one, gone) = (named(&a[1]), named(&a[2]));
            let sits = matches!(&*one, "seat" | "place" | "chair" | "space") && matches!(&*gone, "ticket" | "person" | "visitor" | "passenger" | "guest" | "spectator" | "car");
            if !gone.is_empty() && gone != one && !sits { return None }
            // Nor are the boxes that are left asked for with pencils
            if g.names.len() > 1 && !one.is_empty() && !g.names[1..].iter().any(|n| n.rsplit(' ').next().is_some_and(|w| same(w, &one))) { return None }
            Some((format!("{} * {} - {}", n(0)?, n(1)?, n(2)?), None))
        }
        "candle" => {
            if a[0].unit != a[2].unit || a[2].n >= a[0].n { return None }
            Some((format!("{} {} * {} / ({} - {})", n(1)?, a[1].unit, n(0)?, n(0)?, n(2)?), Some("It was taken to burn at the same rate all the time".into())))
        }
        "spent" => {
            let (has, n, each) = (&a[0], &a[1], &a[2]);
            if has.unit != each.unit { return None }
            let gone = Amount { n: n.n.clone() * each.n.clone(), ..each.clone() };
            if gone.n > has.n { return None }
            let show = |a: &Amount| format!("{} {}", a.number(), a.unit).trim_end().to_string();
            Some((format!("{} minus {}", show(has), show(&gone)), Some(format!("{} times {} were spent", n.number(), show(each)))))
        }
        "both" => {
            if a[0].unit != a[1].unit { return None }
            let show = |a: &Amount| format!("{} {}", a.number(), a.unit).trim_end().to_string();
            Some((format!("{} plus {}", show(&a[0]), show(&a[1])), None))
        }
        "load" => {
            let k = a[0].n.clone() * unit::unit(&a[0].unit)?.factor / (a[1].n.clone() * unit::unit(&a[1].unit)?.factor);
            Some((format!("Floor[{k}]"), Some("Counted by weight alone".into())))
        }
        "buy" => {
            if a[0].unit != a[1].unit && !a[0].unit.is_empty() && !a[1].unit.is_empty() || a[0].n.is_zero() { return None }
            let k = a[1].n.clone() / a[0].n.clone();
            Some((format!("Floor[{}/{}]", n(1)?, n(0)?), (!k.is_int()).then(|| "What is left over is not enough for one more".into())))
        }
        "part" => {
            let who = one(g.names.last()?);
            let k = (0..2).find(|k| a[*k].kind == Kind::Thing(who.into()))?;
            Some((format!("({}/({} + {})) as a percentage", n(k)?, n(0)?, n(1)?), None))
        }
        "ages" => {
            let times = match &a[2].kind { Kind::Thing(t) if t == "time" => a[2].n.clone(), _ => return None };
            let (p, q) = if same(&g.names[0], &g.names[2]) && same(&g.names[1], &g.names[3]) { (&a[0].n, &a[1].n) } else if same(&g.names[1], &g.names[2]) && same(&g.names[0], &g.names[3]) { (&a[1].n, &a[0].n) } else { return None };
            Some((format!("solve {} + x = {}*({} + x)", crate::numbers::plain(p), crate::numbers::plain(&times), crate::numbers::plain(q)), Some("x is the number of years. Below 0 it is so many years ago".into())))
        }
        "ratio" => Some((format!("{{{}}}", { let p: Vec<Rat> = a[1].unit.split(':').map(Rat::parse).collect::<Option<_>>()?; let sum = p.iter().fold(Rat::from(0), |s, x| s + x.clone()); p.iter().map(|x| format!("Quantity[{}, \"{}\"]", a[0].n.clone() * x.clone() / sum.clone(), a[0].unit)).collect::<Vec<_>>().join(", ") }), Some(format!("The parts are to each other as {}", a[1].unit)))),
        "mix" => {
            if a[0].kind != a[2].kind || a[0].unit != a[2].unit || !matches!(a[0].kind, Kind::Of(_)) { return None }
            let of = [0, 2].map(|k| a[k].n.clone() * a[k + 1].n.clone());
            Some((format!("Quantity[{}, \"%\"]", (of[0].clone() + of[1].clone()) / (a[0].n.clone() + a[2].n.clone())), Some(format!("What is pure in both, {} and {} {}, over all of it", crate::numbers::plain(&(of[0].clone() / Rat::from(100))), crate::numbers::plain(&(of[1].clone() / Rat::from(100))), a[0].unit))))
        }
        "doubling" => {
            let span = |x: &Amount| unit::unit(&x.unit).filter(|u| !matches!(x.unit.trim_end_matches('s'), "month" | "year") && u.pi == 0).map(|u| x.n.clone() * u.factor);
            let k = if a[0].unit == a[2].unit { a[2].n.clone() / a[0].n.clone() } else { span(&a[2])? / span(&a[0])? };
            Some((format!("{} * 2^({k})", n(1)?), Some(format!("Doubled once in every {}", a[0].show()))))
        }
        "ladder" | "slope" | "stress" => {
            let si = |k: usize| Some(a[k].n.clone() * unit::unit(&a[k].unit)?.factor);
            let (x, y) = (si(0)?, si(1)?);
            Some(match what {
                "ladder" if x > y => (format!("Quantity[N[ArcCos[{}]/Degree], \"degrees\"]", y / x), Some("The ground was taken as level and the wall as upright".into())),
                "slope" => (format!("Quantity[N[ArcTan[{}]/Degree], \"degrees\"]", x / y), Some("The second length was taken level, and not along the slope".into())),
                "stress" => (format!("Quantity[N[4*{}/(Pi*{}^2)], \"MPa\"]", x / Rat::from(1_000_000), y), Some("The force over the area of the round cross-section, Pi d^2/4".into())),
                _ => return None,
            })
        }
        "cosine" => {
            if a[0].n != Rat::from(2) || a[1].unit != a[2].unit || !a[1].is("m") && !a[1].unit.is_empty() { return None }
            Some((format!("triangle with sides {} and {} and angle {} degrees, third side", a[1].show(), a[2].show(), n(3)?), None))
        }
        "npv" => {
            let k = a.len() - 3;
            if a[k].n != Rat::from(1) || a[k + 1].n != Rat::from(k as i64 - 1) { return None }
            Some((format!("npv of -{}, {} at {}%", n(0)?, a[1..k].iter().map(Amount::number).collect::<Vec<_>>().join(", "), n(k + 2)?), Some("What is paid now counts in full, and each later payment at the end of its year".into())))
        }
        "growth" => (a[2].unit.trim_end_matches('s') == "year" && a[3].unit.trim_end_matches('s') == "year" && a[3].n == Rat::from(1) && a[0].unit == a[1].unit).then(|| (format!("growth from {} to {} in {} years", a[0].number(), a[1].number(), a[2].number()), Some("The same per cent every year".into()))),
        "bent" => same(&g.names[2], &g.names[1]).then(|| (format!("refraction from {} into {} at {} degrees", g.names[0], g.names[1], a[0].number()), Some("The angles are taken from the upright on the surface".into()))),
        "cost" | "kwh" => {
            // Three hours a day and thirty days
            let days = |x: &Amount| match x.unit.trim_end_matches('s') { "day" => Some(x.n.clone()), "week" => Some(x.n.clone() * Rat::from(7)), "month" if x.n == Rat::from(1) => Some(Rat::from(30)), "year" => Some(x.n.clone() * Rat::from(365)), _ => None };
            let each = days(&a[2])?;
            let over = days(&a[3])? / each;
            let mut said = "It was taken to run at full power all of this time".to_string();
            if let u @ ("month" | "year") = a[3].unit.trim_end_matches('s') { said += &format!(". A {u} was counted as {} days", if u == "month" { 30 } else { 365 }) }
            let used = format!("{} * {} * {}", a[0].show(), a[1].show(), Amount { n: over, ..a[3].clone() }.number());
            if what == "kwh" { return Some((format!("{used} in kWh"), Some(said))) }
            if a[5].unit.to_lowercase() != "kwh" || a[5].n != Rat::from(1) { return None }
            Some((format!("{used} * {} / (1 kWh)", n(4)?), Some(said)))
        }
        _ => None,
    }
}
fn known(p: &Plot, told: &[Vec<Tok>], q: &[Tok]) -> Option<Said> {
    let rows: Vec<&str> = p.told.split(" . ").collect();
    let clean = |t: &[Tok]| t.iter().filter(|x| !matches!(x, Tok::Word(w) if w == "," || w == "please" || w == "then")).cloned().collect::<Vec<Tok>>();
    let q = clean(q);
    for o in orders(told.len()).into_iter().filter(|_| rows.len() == told.len()) {
        let mut so = vec![Got::default()];
        for (row, k) in rows.iter().zip(o) {
            let row = row.replace(" ,", "").replace("(,) ", "");
            let t = clean(&told[k]);
            so = so.iter().flat_map(|g| all(&row, &t, g)).collect();
        }
        for g in so {
            for (ask, to, note) in p.asks {
                let Some(g) = all(&ask.replace(" ,", ""), &q, &g).into_iter().next() else { continue };
                if !to.contains([' ', '$']) {
                    if let Some(x) = made(to, &g) { return Some(x) }
                    continue;
                }
                // From 240 people to 300 euros is no change, and the root of a hectare no length
                let things: Vec<&str> = g.amounts.iter().filter_map(|a| if let Kind::Thing(t) = &a.kind { Some(t.as_str()) } else { None }).collect();
                if to.starts_with("percent change") && matches!(things[..], [a, b] if a != b) || to.contains("$1r") && !g.amounts[0].unit.contains(['^', ' ']) || to.contains("$1k") && !g.amounts[0].unit.ends_with("^3") { continue }
                let fill = |s: &str| g.amounts.iter().enumerate().rev().fold(s.to_string(), |s, (k, a)| {
                    let root = a.unit.trim_end_matches("^2").trim_start_matches("square ");
                    s.replace(&format!("${}n", k + 1), &a.number()).replace(&format!("${}u", k + 1), &a.unit).replace(&format!("${}r", k + 1), root).replace(&format!("${}k", k + 1), a.unit.trim_end_matches("^3")).replace(&format!("${}", k + 1), &if a.unit.contains(':') { a.unit.clone() } else if a.unit == "%" { format!("{}%", a.number()) } else { a.show() })
                });
                return Some((fill(to), (!note.is_empty()).then(|| fill(note))));
            }
        }
    }
    None
}
/// "A number is multiplied by 4 and then 7 is added. The result is 39." The steps in their order, as one formula
fn puzzle(told: &[Vec<Tok>], q: &[Tok]) -> Option<Said> {
    let words = |t: &[Tok]| t.iter().map(|x| match x { Tok::Word(w) => w.clone(), Tok::Is(a) => if a.kind == Kind::Thing("time".into()) { format!("{} times", a.number()) } else { a.number() } }).collect::<Vec<_>>().join(" ");
    let q = words(q);
    let q: Vec<&str> = q.split(' ').filter(|w| !matches!(*w, "the" | "my" | "a" | "original" | "it" | "this")).collect();
    if !matches!(q[..], ["what" | "which" | "find", "is" | "was", "number"] | ["what" | "which", "number", "is" | "was"] | ["find", "number"] | ["what", "is" | "was"]) { return None }
    let all = told.iter().map(|t| words(t)).collect::<Vec<_>>().join(" , ").replace(" and then ", " , ").replace(" then ", " , ").replace(" and ", " , ");
    let (mut x, mut end) = (String::new(), None);
    for c in all.split(" , ").map(str::trim).filter(|c| !c.is_empty()) {
        if end.is_some() { return None }
        // "If a number is doubled", "I multiply it by 4", "7 is added"
        let w: Vec<&str> = c.split(' ').filter(|w| !matches!(*w, "if" | "when" | "you" | "i" | "we" | "is" | "the" | "to" | "it" | "this" | "that" | "from")).collect();
        let w: Vec<&str> = match w[..] { ["a", "number", ref r @ ..] if x.is_empty() => { x = "n".into(); r.to_vec() } [v, "a", "number", ref r @ ..] if x.is_empty() => { x = "n".into(); [&[v], r].concat() } _ => w };
        if x.is_empty() { return None }
        let whole = |n: &str| unit::number(n).is_some();
        x = match w[..] {
            ["multiplied" | "multiply", "by", n] if whole(n) => format!("({x})*({n})"),
            ["divided" | "divide", "by", n] if whole(n) => format!("({x})/({n})"),
            ["doubled" | "double"] | ["2", "times"] => format!("({x})*2"),
            ["tripled" | "triple"] => format!("({x})*3"),
            ["halved" | "halve"] => format!("({x})/2"),
            ["squared" | "square"] => format!("({x})^2"),
            [n, "added"] | ["add", n] | ["increased", "by", n] if whole(n) => format!("({x} + {n})"),
            [n, "subtracted" | "taken-away"] | ["subtract" | "take" | "take-away", n] | [n, "taken", "away"] | ["decreased" | "reduced", "by", n] if whole(n) => format!("({x} - {n})"),
            ["result", n] | ["get", n] | ["result", "=", n] | ["comes", "out", n] | [n, "comes", "out"] if whole(n) => { end = Some(n.to_string()); x }
            _ => return None,
        };
    }
    (x != "n").then_some(())?;
    Some((format!("solve {x} = {}", end?), Some("n is the number".into())))
}
pub fn read(t: &str) -> Option<Said> {
    if t.len() > 400 || t.contains(['=', '[', '{', '^']) || !t.contains(|c: char| c.is_ascii_digit()) { return None }
    const PARTS: [(&str, &str); 10] = [("one third", "1/3"), ("a third", "1/3"), ("two thirds", "2/3"), ("one quarter", "1/4"), ("a quarter", "1/4"), ("three quarters", "3/4"), ("one half", "1/2"), ("half of", "1/2 of"), ("half full", "1/2 full"), ("half-full", "1/2 full")];
    let t = digits(&PARTS.iter().fold(crate::rates::small(t), |t, (a, b)| t.replace(a, b)));
    // "How many litres of paint for 45 m2, two coats, 10 m2 per litre" begins with the question, and "npv at 10%" is one without a question word
    let (told, q) = match split(&t) {
        Some((v, q)) if v.is_empty() => q.split_once(", ").map(|(q, s)| (vec![s.to_string()], q.to_string()))?,
        Some(x) => x,
        None => t.rsplit_once(", ").map(|(s, q)| (vec![s.to_string()], q.to_string()))?,
    };
    if told.is_empty() || told.len() > 3 { return None }
    let coins = money(&t);
    let told: Vec<Vec<Tok>> = told.iter().map(|s| tokens(s, coins)).collect();
    let q = tokens(&q, coins);
    PLOTS.iter().find_map(|p| known(p, &told, &q)).or_else(|| puzzle(&told, &q))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn stories_of_every_schoolbook() {
        let mut wrong = vec![];
        for (q, a) in [
            ("A field is 120 m long and 80 m wide. How many hectares is that?", "120 m * 80 m in hectares"), ("A room is 4.5 m long and 3.2 m wide. How many square metres of carpet do I need?", "4.5 m * 3.2 m in m^2"), ("A garden is 12 m by 8 m. How much fence do I need to go around it?", "2 * (12 m + 8 m)"),
            ("A room is 5 m by 4 m. A tile is 50 cm by 50 cm. How many tiles do I need?", "5 m * 4 m / (50 cm * 50 cm)"), ("The bathroom floor is 3 m by 2.4 m. One tile is 30 cm by 30 cm. How many tiles do I need?", "3 m * 2.4 m / (30 cm * 30 cm)"),
            ("A wall is 6 m long and 2.5 m high. One litre of paint covers 8 m2. How many litres do I need for two coats?", "6 m * 2.5 m / (8 m^2) * (1 litre) * 2 in litres"), ("A pool is 8 m long, 4 m wide and 1.5 m deep. How many litres of water does it hold?", "8 m * 4 m * 1.5 m in litres"),
            ("A phone cost 500 and now costs 425. By what percent did it drop?", "percent change from 500 to 425"), ("The rent is 850 euros. It goes up by 4%. What is the new rent?", "850 plus 4%"), ("A shop buys a lamp for 30 and sells it for 45. What is the markup in percent?", "(45 - 30)/(30) as a percentage"),
            ("Two resistors of 6 ohm and 3 ohm are in parallel. What is the total resistance?", "6 ohm, 3 ohm in parallel"), ("A heater has 2000 W and runs 3 hours a day. How much does it cost in 30 days at 0.30 per kWh?", "2000 W * 3 hours * 30 * 0.3 / (1 kWh)"), ("A battery has 3000 mAh. The device draws 150 mA. How long does it last?", "3000 mAh / (150 mA) in hours"),
            ("A cinema has 18 rows with 24 seats each. 150 tickets were sold. How many seats are free?", "18 * 24 - 150"), ("A pizza has 8 slices. Three friends eat 2 slices each. What fraction is left?", "(8 - 3 * 2)/8"), ("There are 365 days in a year. How many weeks is that?", "365 days in weeks"),
            ("A square garden has an area of 144 m2. How long is one side?", "Quantity[Sqrt[144], \"m\"]"), ("Anna is 8 years old and her mother is 34. In how many years will her mother be three times as old as Anna?", "solve 34 + x = 3*(8 + x)"), ("A father is 40 and his son is 12. How old was the father when the son was born?", "40 - 12"),
            ("A tree casts a shadow of 9 m. At the same time a 1.5 m stick casts a shadow of 2 m. How high is the tree?", "9 m * (1.5 m) / (2 m)"), ("A tree throws a shadow of 9 m. At the same time a stick of 1 m throws a shadow of 1.5 m. How tall is the tree?", "9 m * (1 m) / (1.5 m)"), ("A bacteria culture doubles every 30 minutes. It starts with 100. How many are there after 4 hours?", "100 * 2^(8)"),
            ("I mix 3 litres of 20% juice with 2 litres of 50% juice. What percentage is the mixture?", "Quantity[32, \"%\"]"), ("A rope of 12 m is cut in the ratio 1:3. How long are the pieces?", "{Quantity[3, \"m\"], Quantity[9, \"m\"]}"), ("A tank is one third full. After adding 200 litres it is half full. How much does the tank hold?", "200 litres / (0.5 - (1/3))"),
            ("A shirt is reduced by 20 percent and then by another 10 percent. How much is the total discount?", "(1 - (1 - 20/100)*(1 - 10/100)) as a percentage"), ("12 eggs cost 3.60, 10 eggs cost 2.80. Which is cheaper per egg?", "which is cheaper 12 for 3.6 or 10 for 2.8"), ("a garden 20 m by 15 m has a pond of 4 m by 3 m in it. how much lawn is left", "20 m * 15 m - 4 m * 3 m in m^2"), ("A sum of 2000 euros earns 3 percent interest a year. How much is there after 5 years?", "compound interest on 2000 at 3% for 5 years"),
            ("A roll of wallpaper covers 5 m2. How many rolls do I need for 38 m2?", "Ceiling[38/5]"), ("A population of 5000 grows by 2% per year. How big is it after 10 years?", "5000*(1 + 2/100)^10"), ("A town of 5000 shrinks by 2% per year. How big is it after 10 years?", "5000*(1 - 2/100)^10"), ("A triangle has sides of 5, 12 and 13 cm. What is its area?", "area of triangle with sides 5 cm, 12 cm, 13 cm"),
            ("There are 8 runners in a race. In how many ways can the first three places be taken?", "8*7*6"), ("A plane leaves at 14:20 and flies 3 h 50 min. When does it land?", "230 min after 14:20"),
            ("A shirt costs 25 euros and trousers cost 45 euros. How much do both cost together?", "25 euros plus 45 euros"), ("A rope is 15 m long. I cut off 3 pieces of 2 m. How much is left?", "15 m - 3 * 2 m"), ("The scale of a plan is 1:200. A room is 3 cm long on it. How long is it really?", "3 cm * 200 in m"),
            ("A lift carries 600 kg. How many people of 75 kg can ride in it?", "Floor[8]"), ("The perimeter of a square is 36 m. How big is its area?", "(36 m)^2 / 16"), ("A pool is filled by two pipes in 6 and 3 hours. How long do both take together?", "1/(1/6 + 1/3) * 1 hours"), ("In a class of 30 there are twice as many girls as boys. How many boys are there?", "30*(1)/(3)"),
            ("Ben has 25 euros. He buys 3 books for 6 euros each. How much money does he have left?", "25 euros minus 18 euros"), ("A candle is 30 cm long. After 2 hours it is 24 cm long. How long does it burn in total?", "2 hours * 30 / (30 - 24)"),
            ("The parking garage charges 2.50 for the first hour and 1.50 for each additional hour. What do I pay for 4 hours?", "2.5 plus 4.5"), ("A tank holds 60 litres and is 3/4 full. How many litres are in it?", "0.75 * 60 litres"), ("A train is 200 m long and drives 72 km/h. How long does it take to pass a signal?", "(200 m) / (72 km) * (1 hour) in s"), ("A wire of 2.4 m is bent into a square. How long is one side?", "2.4 m / 4"), ("An angle of a triangle is 40 degrees and another is 75 degrees. How big is the third?", "Quantity[180 - 40 - 75, \"degrees\"]"), ("A taxi charges 3 euros plus 2 euros per km. What does a 12 km ride cost?", "3 euros plus 24 euros"), ("3 friends share a bill of 84 euros. How much does each of them pay?", "84 euros / 3"), ("A cube has a volume of 64 cm3. How long is one edge?", "Quantity[64^(1/3), \"cm\"]"),
            ("There are 12 boys and 18 girls in a class. What percent are girls?", "(18/(12 + 18)) as a percentage"), ("15 of the 60 seats are empty. What fraction is that?", "15/60"), ("3/4 of a number is 27. What is the number?", "solve (0.75)*n = 27"), ("half of my 28 stickers are gone, how many are left", "28 * (1 - 0.5)"), ("an ice cream costs 1.40, how many can i buy for 10 euros", "Floor[10/1.4]"),
            ("Sound travels 343 m/s. The thunder comes 4 s after the lightning. How far away is the storm?", "343 m / (1 s) * (4 s)"), ("A 60 W bulb burns 5 hours. How much energy does it use?", "60 W * 5 hours in kWh"), ("A battery of 5000 mAh is charged with 2 A. How long does it take?", "5000 mAh / (2 A) in hours"),
            ("A 12 V battery drives a current of 0.5 A through a lamp. What is its resistance?", "12 V / (0.5 A) in ohm"), ("On a map 1:50000 two villages are 7 cm apart. How far is that really?", "7 cm * 50000 in km"),
            ("A number is multiplied by 4 and then 7 is added. The result is 39. What is the number?", "solve ((n)*(4) + 7) = 39"), ("In an election 12400 people voted for A and 8600 for B. What percent did A get?", "12400/(12400 + 8600) as a percentage"),
        ] {
            if read(q).map(|x| x.0).as_deref() != Some(a) { wrong.push(format!("{q}: {:?}, not {a}", read(q).map(|x| x.0))) }
        }
        for (q, a) in [
            ("How many litres does a cylindrical barrel hold, diameter 40 cm, height 90 cm?", "volume of a cylinder with diameter 40 cm and height 90 cm in litres"),
            ("A ladder is 6 m long and its foot is 2 m from the wall. What angle does it make with the ground?", "Quantity[N[ArcCos[1/3]/Degree], \"degrees\"]"),
            ("The roof rises 3 m over 4 m, what is the pitch in degrees?", "Quantity[N[ArcTan[3/4]/Degree], \"degrees\"]"),
            ("a 100 watt lamp runs 5 hours a day, what does it cost in 10 days at 0.30 per kWh", "100 watt * 5 hours * 10 * 0.3 / (1 kWh)"),
            ("Two sides 4 and 6 with a 50 degree angle between them, how long is the third side?", "triangle with sides 4 and 6 and angle 50 degrees, third side"),
            ("Three machines with 70 dB each, how loud together?", "how loud are 3 machines of 70 db together"),
            ("20 kN pull on a round bar 10 mm in diameter, what stress", "Quantity[N[4*1/50/(Pi*1/100^2)], \"MPa\"]"),
            ("Invest 500 now, get 200, 200 and 200 in years 1 to 3, npv at 5%", "npv of -500, 200, 200, 200 at 5%"),
            ("Sales grew from 80 to 120 in 4 years, growth per year", "growth from 80 to 120 in 4 years"),
            ("Light goes from air into glass at 40 degrees, angle in the glass", "refraction from air into glass at 40 degrees"),
            ("How many litres of paint for 30 m2, two coats, 8 m2 per litre?", "30 m^2 * 2 / (8 m^2) * (1 litre) in litres"),
            ("How many tonnes of sand for 5 m by 3 m, 10 cm deep, 1.5 t per m3?", "5 m * 3 m * (10 cm) * (1.5 t) / (1 m^3) in t"),
            ("Height 300 cm with 15 steps, how high is each step?", "300 cm / 15"),
            ("A bus leaves at 21:50 and arrives at 5:05, how long is the journey?", "from 21:50 to 5:05"),
            ("A gear with 60 teeth driven by 20 teeth at 1200 rpm, how fast does it turn?", "gears with 20 and 60 teeth at 1200 rpm"),
            ("A coat went up 10% and then down 10%, is it the same price?", "100 plus 10% then minus 10%"),
            ("Half life 5 days, 60 g at the start, how much is left after 15 days?", "60 g with a half life of 5 days after 15 days"),
            ("A disease affects 2%, the test catches 95% and is wrong for 4% of healthy people. I test positive, how likely am I ill?", "prevalence 2%, sensitivity 95%, false positive rate 4%"),
        ] {
            if read(q).map(|x| x.0).as_deref() != Some(a) { wrong.push(format!("{q}: {:?}, not {a}", read(q).map(|x| x.0))) }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }
    /// One word that changes the meaning, or a question about something that was not told
    #[test]
    fn not_these() {
        let mut wrong = vec![];
        for q in [
            "A field is 120 m long and 80 m wide on average only half. How many hectares is that?", "A phone cost 500 and now costs 425 without tax. By what percent did it drop?", "A shop buys a lamp for 30 and does not sell it for 45. What is the markup in percent?", "A pizza has 8 slices. Three friends eat 2 slices. What fraction is left?",
            "A father is 40 and his son is 12. How old was the father when the daughter was born?", "Two resistors of 6 ohm and 3 ohm are in parallel. What is the current?", "I mix 3 litres of 20% juice with 2 kg of 50% juice. What percentage is the mixture?",
            "A ladder is 2 m long and its foot is 6 m from the wall. What angle does it make with the ground?", "How many litres of paint for 30 m2, two doors, 8 m2 per litre?", "Light goes from air into glass at 40 degrees, angle in the water", "Invest 500 now, get 200, 200 and 200 in years 1 to 5, npv at 5%", "Two sides 4 m and 6 cm with a 50 degree angle between them, how long is the third side?", "Sales grew from 80 to 120 in 4 months, growth per year", "A company had 240 employees and now has 300 euros. What is the increase in percent?",
        ] {
            if let Some(x) = read(q) { wrong.push(format!("{q}: {x:?}")) }
        }
        assert!(wrong.is_empty(), "{}", wrong.join("\n"));
    }
}
