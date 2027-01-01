//! Whole sentences as people type them, each turned into the plain wording that a reader knows. A star takes any words, a # takes a
//! number or a measure. What was read stands under the question, so nobody has to guess what was made of a sentence.
use crate::teller::Said;
use crate::words::fits;

pub(crate) const SAID: &[(&str, &str)] = &[
    // ---------- kitchen ----------
    ("(how) (much) salt (do) (i) (need) (for|in) (a) # brine (with|in|for) # (of) water", "$1 of $2 * 1 kg/l"),
    ("# (of) (a) chicken|turkey|beef|roast|pork|lamb|ham|joint|meat (at|for) # per|a|every pound|lb plus|and|+ #", "$1 * $2 / (1 pound) + $3"),
    ("# (of) (a) chicken|turkey|beef|roast|pork|lamb|ham|joint|meat (at|for) # per|a|every kilo|kilogram|kg plus|and|+ #", "$1 * $2 / (1 kg) + $3"),
    ("(if) (a|one) (*) pack|box|bag|carton|case|bundle of # (*) costs|cost|is # (,) (then) how|what (much) (is|does|do|for) (the) (price|cost) (of) (for) (one|each|1) (piece|item) (cost)", "$4 / $2"),
    ("# (kids|children|people|friends|persons) share # * (equally|evenly) (,) how many (*) (are|is) left (over)", "$2 mod $1"),
    ("(if|when) (i) (need|have|want) # (of) (sugar|flour|butter|milk|water|rice|oil) but|and (i|am) (am) doubling|double|doubled (the|my) (recipe) (,) how (much) (is) (do) (it|that|i) (need)", "$1 * 2"),
    ("double|twice #", "$1 * 2"),
    ("triple|thrice #", "$1 * 3"),
    ("# tripled", "$1 * 3"),
    ("# halved", "$1 / 2"),
    ("halve #", "$1 / 2"),
    ("(i) (we) bought|buy|ordered|order|got|have # * at|for # each|apiece (,) how much (is|does|do|will|did) (that|it|i|we) (cost|pay|spend) (in) (total|all|altogether)", "$1 * $3"),
    ("(i) (we) earn|make|get # (a|per) (month|year|week) (and) (but) pay|lose # (tax|taxes|in) (tax|taxes) (,) (what|how) (much) (is|do) (i|we) (left|keep|have|remains) (left|over)", "$1 minus $2"),
    ("(if) (something|it|a|an|the) (*) costs|cost # after (a|an) # discount|off|reduction|sale (,) what|how (much) (was|did) (it|the) (original|old) (price) (cost) (before) (originally)", "what was the price before a $3 discount if it is now $2"),
    ("how many * (are) (in) (a) dozen", "12"),
    ("what|whats|how (is) (much|many) (is) (a) dozen", "12"),
    ("(how) (much|many) (cubic) (metres|meters|feet|yards) (of) concrete (do) (i|we) (need) for|in (a) slab (of) # x|by|* # x|by|* # (thick|deep)", "volume of a box $1 by $2 by $3"),
    ("area of (a|the) wall (of) # by|x # minus|without|less (a|the) door|window (of) # by|x #", "$1 * $2 - $3 * $4 in m^2"),
    ("(what) (is) (the) (rise|height) (of) (a) # slope|grade|gradient|incline over|on|along #", "$1 of $2"),
    ("# - # in inches|inch", "$1 inch - $2 inch"),
    ("# + # in inches|inch", "$1 inch + $2 inch"),
    ("awg # wire diameter (*)", "awg $1 diameter"),
    ("(what) (is) (the) price|amount|cost without|before|excluding # vat|tax|gst if|when (the) gross (price|amount) is #", "net price from $2 gross with $1 vat"),
    ("int * from * to *", "integrate $1 from $2 to $3"),
    ("numerically integrate *", "integrate $1"),
    ("how much (of) # (is|are) (left|remains|remain) after # half lives|half-lives (left)", "$1 / 2^$2"),
    ("how many bits (do) (i) (need) (are) (needed) (for|to) (store|represent|encode) # (different|distinct) values|states|numbers|symbols", "BitsNeeded[$1 - 1]"),
    ("(my) (*) (was|is) born on # (,) how old (is|will|was) (he|she|it|i|they|my) (*) (be) on #", "how old is somebody born on $2 on $4"),
    ("delay (time) (for|of) (a|an) * at # (bpm)", "how long is a $1 note at $2 bpm"),
    ("(how) (many) beats (are) (there) in # at # bpm", "$1 * $2 / minute"),
    ("sum of (the) first # primes|prime (numbers)", "Total[Prime[Range[$1]]]"),
    ("how loud is # in decibels|decibel|db", "$1 in dB"),
    ("(what) (is) (the) speed of sound (in) (air) divided by # hz|hertz", "wavelength of $1 hz"),
    ("steady-state error of|for * (with|in|under) unity feedback (to|for|after|with) (a) (unit) (step|ramp) (input)", "steady state error of $1"),
    ("is there a prime (number) between # and #", "primes between $1 and $2"),
    ("(lp) max|maximize|maximise * s.t|st|subject-to *", "maximize $1 subject to $2"),
    ("(lp) min|minimize|minimise * s.t|st|subject-to *", "minimize $1 subject to $2"),
    ("(what) (is) (the) (pace) (for) (a) half marathon (in) # pace per mile|kilometer|kilometre|km", "pace for a half marathon in $1"),
    ("(what) (is) (the) (pace) (for) (a) marathon (in) # pace per mile|kilometer|kilometre|km", "pace for a marathon in $1"),
    ("capo # (with|playing|using) (a) * (chord|shape|shapes) (,) what|which key (is) (it|that) (in)", "capo $1 $2 $2"),
    ("how big|large|much is (a|an|one) hectare", "1 hectare in m^2"),
    ("how big|large|much is (a|an|one) acre", "1 acre in m^2"),
    ("(how) (much|many) (litres|liters) (of) water (is|are|fits) (in) (a) # (by|x) # (swimming) pool (that|which) (is) # deep", "volume of a box $1 by $2 by $3 in L"),
    ("(how) (much|many) (litres|liters) (of) water (is|are|fits) (in) (a) (swimming) pool (that|which) (is) (of) # by|x # (by|x|and) # (deep)", "volume of a box $1 by $2 by $3 in L"),
    ("add # and|to|plus #", "$1 + $2"),
    ("(what|whats|what's) time is # in|at *", "$1 in $2"),
    ("take|subtract # away from #", "$2 - $1"),
    ("(what) (number) plus|and # is|equals|gives|makes|=|equal-to #", "x + $1 = $2"),
    ("(what) (number) minus|less # is|equals|gives|makes|=|equal-to #", "x - $1 = $2"),
    ("(what) (number) times|multiplied-by # is|equals|gives|makes|=|equal-to #", "x * $1 = $2"),
    ("(what) (number) divided-by|over # is|equals|gives|makes|=|equal-to #", "x / $1 = $2"),
    ("(what|which|in) (what|which) country is * (in|located|situated) (in)", "where is $1"),
    ("fibonacci # number|term", "$1 fibonacci number"),
    ("# people|persons|friends|kids|children (and|,) # * (,) how many (does|do|for|is|are) (it) (each|per) (one|person) (each) (get|gets)", "$2 / $1"),
    ("circumference (of|is) # (,) (find|what|whats) (is) (the) diameter", "diameter of a circle with circumference $1"),
    ("circumference (of|is) # (,) (find|what|whats) (is) (the) radius", "radius of a circle with circumference $1"),
    ("(equation) (of) (the|a) line through|at * parallel to *", "line parallel to $2 through $1"),
    ("(equation) (of) (the|a) line through|at * perpendicular to *", "line perpendicular to $2 through $1"),
    ("(equation) (of) (the|a) parallel line to * through *", "line parallel to $1 through $2"),
    ("(equation) (of) (the|a) perpendicular line to * through *", "line perpendicular to $1 through $2"),
    ("quadratic (formula) (with) (for) # # #", "($1)x^2 + ($2)x + ($3) = 0"),
    ("poisson (distribution) (with) lambda|mean|rate (=|of) # (and|,) x|k|for (=) #", "poisson($1) P(X=$2)"),
    ("urlencode *", "url encode $1"),
    ("(how) (much) (is) (what) (is) a|one half (of) # in|to *", "1/2 * $1 in $2"),
    ("(how) (much) (is) (what) (is) half (of) # in|to *", "1/2 * $1 in $2"),
    ("(how) (much) (is) (what) (is) a|one third (of) # in|to *", "1/3 * $1 in $2"),
    ("is # (on) (a) (the) weekend|weekday|workday", "day of the week $1"),
    ("one|1 and a half *", "1.5 $1"),
    ("two|2 and a half *", "2.5 $1"),
    ("three|3 and a half *", "3.5 $1"),
    ("(if) x is|equals # (,) (then) what|whats|what's (is) *", "$2 where x = $1"),
    ("area of (a) trapezoid|trapezium (with) (sides) # # height #", "area of trapezoid $1 $2 $3"),
    ("(how) (much|many) (liters|litres) (of) (water) fits|fit|goes|is (fit) in|into (a|an|the) cylinder|tube|glass|vase|bucket|tank # wide|diameter (and|,) (is) # high|tall|deep|long", "volume of cylinder with diameter $1 and height $2 in L"),
    ("water freezing point *", "freezing point of water $1"),
    ("water boiling point in *", "boiling point of water in $1"),
    ("(how) (many) (days|long) (are|is) (in) a mars|martian year", "how long is a year on mars"),
    ("what time is noon in * in *", "noon in $1 in $2"),
    ("(what) (is) (the) 2's|2s|twos|two's complement of # in|with|using # bit|bits", "$1 in two's complement $2 bits"),
    ("(how) (much) force is|does|do # (have|exert)", "weight of $1"),
    ("convert # to|in|into (an|the) (ip|address) range", "ip range of $1"),
    ("(i|we) (drove|did|went|got) # on|with|using # liters|litres|l (of) (gas|fuel|petrol|diesel) (,) (what|whats) (is) (was) (my|the) (fuel|gas) (consumption|mileage|economy)", "fuel consumption $1 $2 liters"),
    ("(i|we) (drove|did|went|got) # on|with|using # gallons|gallon|gal (of) (gas|fuel|petrol|diesel) (,) (what|whats) (is) (was) (my|the) (fuel|gas) (consumption|mileage|economy)", "fuel consumption $1 $2 gallons"),
    ("(if) a|my|the|our car|truck|van uses|needs|burns|consumes # (of) (gas|fuel|petrol|diesel) per|every|for # (,) how much|many (gas|fuel|petrol|diesel|liters|litres|gallons) (does|do|will|is) (it|i|we) (need|use|needed) for|in|on #", "$1 * ($3) / ($2)"),
    ("(how) (many) liters|litres (are) (fit) in|of (a|an) # (fish|gas|fuel|water) tank|bucket|barrel|aquarium|jug|container|keg|drum", "$1 in liters"),
    ("(how) (many) gallons (are) (fit) in|of (a|an) # (fish|gas|fuel|water) tank|bucket|barrel|aquarium|jug|container|keg|drum", "$1 in gallons"),
    ("million vs|versus|or billion", "how many millions are in a billion"),
    ("billion vs|versus|or trillion", "how many billions are in a trillion"),
    ("(whats|what's|what) (is) (the) diff between|of * and *", "difference between $1 and $2"),
    ("(my) height (is|of) # in|to *", "$1 in $2"),
    ("(what) (is) (the) voltage|tension (drop) (across|over|at|on) (a) # (resistor|resistance) at|with|and|for (a) (current) (of) #", "voltage for $1 and $2"),
    ("(what) (is) (the) current (through|in) (a) # (resistor|resistance) at|with|and|for (a) (voltage) (of) #", "current for $1 and $2"),
    ("(how) (many) subsets (does|has|of|in) (are) (there) (of|in) (a|the) (set) (of|with) # (elements|items|members|things) (have)", "2^$1"),
    ("(how) (many) (aa|aaa|c|d) batteries (of) (1.5) (v|volts) (do) (i) (need) for|to-make|to-get # v|volt|volts", "$1 V / 1.5 V"),
    ("(what) (is) (how) (long) (is) (a) # k|km at (a) (pace) (of) # per|a|/ km|kilometer|kilometre", "finishing time for a $1 km at $2 per km"),
    ("(what) (is) (how) (long) (is) (a) # k|km at (a) (pace) (of) # /km", "finishing time for a $1 km at $2 per km"),
    ("(what) (are) (the) angles in|of|inside (a|an) *", "sum of the interior angles of a $1"),
    ("(how) (many) combinations (are|does|do) (there) (of|with|in|for|has|have) (a) # digits|digit (code|lock|pin|number|padlock) (have)", "10^$1"),
    ("who was|were (the) president (of) (the) (us|usa) in #", "who was the president of the united states in $1"),
    ("(what|which) (is) (the) closest|nearest exoplanet|extrasolar-planet (to) (us|earth|the|from) (earth) (sun)", "planets of proxima centauri"),
    ("which exoplanet is (the) closest|nearest (to) (us|earth)", "planets of proxima centauri"),
    ("half life|half-life of * (,) how much (is) (left|remains) (is) (left) after *", "how much $1 is left after $2"),
    ("(what) (does) a|an|one * weigh|weighs", "how heavy is a $1"),
    ("(i) (have|got|with) # (of) *, each|every|one|per # takes|needs|uses|requires|weighs (about) # (,) how many # (can) (could) (will) (i|we|do|it) (make|bake|get|makes)", "$1 / $4"),
    ("(oven|recipe|it|cooker) (says) gas mark # (what|how|is) (is) (that|it|much|hot) (in) (degrees|celsius)", "gas mark $1 in celsius"),
    ("(oven|recipe|it|cooker) (says) gas mark # (what|how|is) (is) (that|it|much|hot) (in) fahrenheit", "gas mark $1 in fahrenheit"),
    ("recipe (is) for|serves # (people|persons|servings) uses|needs|takes|has|with|and # (,) (and) (but) (i|we) (am|are) (want|need|have|to) (to) (cook|cooking|make|making|bake|baking|do) (it) for #", "scale recipe for $1 people to $3 people: $2"),
    // ---------- measures in sentences ----------
    ("(i) (am) # (tall|high|long|wide|heavy) (,) how|what (tall|much|high|is|long|wide|heavy) (is|am) (that|it|this|i) in *", "$1 in $2"),
    ("i am # (tall) (and) (i) weigh # (,) what|whats|what's|how (is|high) (is) (my) bmi", "bmi $2 $1"),
    ("i weigh # (and) (i) (am) # (tall) (,) what|whats|what's|how (is|high) (is) (my) bmi", "bmi $1 $2"),
    ("(a|an|my|the) engine|car|motor (has|with|makes|of) # in *", "$1 in $2"),
    ("horsepower|hp of #", "$1 in hp"),
    ("(what) (does|do) # weigh|weighs", "weight of $1"),
    ("how much does|do # weigh", "weight of $1"),
    ("how heavy is|are #", "weight of $1"),
    ("wire gauge # (awg) (in) (mm|mm2)", "awg $1 diameter"),
    // ---------- shapes and rooms ----------
    ("(my|the|a) garden|yard|field|plot|lawn (is) (measures) # (,) (how) (much|long|many) (metres|meters|feet) (of) fence|fencing (do|will) (i|we) (need)", "how much fence do I need for a garden $1"),
    ("(radius) (of) (a) circle|circumference (is|of|with) (circumference) *, (what|find) (is) (the) radius", "radius of a circle with circumference $1"),
    ("(what|find) (is) (the) radius if|when|for|with|from (the) circumference (is|of|=) #", "radius of a circle with circumference $1"),
    ("(what|find) (is) (the) diameter if|when|for|with|from (the) circumference (is|of|=) #", "diameter of a circle with circumference $1"),
    ("(what|find) (is) (the) circumference if|when|for|with|from (the) diameter (is|of|=) #", "circumference of a circle with diameter $1"),
    ("(what|find) (is) (the) circumference if|when|for|with|from (the) radius (is|of|=) #", "circumference of a circle with radius $1"),
    ("(what|find) (is) (the) area if|when|for|with|from (the) circumference (is|of|=) #", "area of a circle with circumference $1"),
    ("(a) (round|cylindrical|cylinder) tank|barrel|cylinder|pipe|can|pool (with) # diameter (and) # high|tall|long|deep|height|length (,) how many litres|liters", "volume of cylinder with diameter $1 and height $2 in litres"),
    ("(a) (round|cylindrical|cylinder) tank|barrel|cylinder|pipe|can|pool (with) # radius (and) # high|tall|long|deep|height|length (,) how many litres|liters", "volume of cylinder with radius $1 and height $2 in litres"),
    ("(a|the) (right) (triangle) (with) hypotenuse (is|of) # (and) (one) leg|side|cathetus (is|of) # (,) (what|find) (is|the) (the) (other|missing|second) (leg|side|one)", "right triangle hypotenuse $1 leg $2"),
    ("room|floor|carpet (of|is) # how many|much sq|square feet|ft (of) (carpet|floor|flooring)", "area of rectangle $1 in square feet"),
    ("room|floor|carpet (of|is) # how many|much sq|square meters|metres|m (of) (carpet|floor|flooring)", "area of rectangle $1 in square metres"),
    ("(a) (concrete) slab|foundation|patio|bed|driveway|path|trench (of) (is) # by # (and|by|,) # thick|deep|high (,) how many|much *", "volume of a box $1 by $2 by $3 in $4"),
    ("(how) (many) bricks (do) (i) (need) for a|the wall (of) # long|wide (and|by|,) # high|tall", "bricks for a wall $1 by $2"),
    ("(roof) pitch # in degrees", "arctan($1) in degrees"),
    ("how high can|could|does|will (i) (it) (a|the) (reach) (get) (go) with a|the # ladder if|when (the|its) (foot|base|bottom) (is) # from the wall", "ladder $1 long is $2 from the wall how high does it reach"),
    ("(a) (tv|monitor|screen) # inch|inches (tv|monitor|screen) dimensions|size|width|height (in) (cm)", "$1 inch tv width and height"),
    ("* cube|cubes (with) (a) (side|edge) (of) # (side|sides|edge|edges)", "$1 cube $2"),
    ("solve|solutions (of) (for) * between|in|on (the) (interval) * and *", "solve $1 from $2 to $3"),
    ("* solutions|solution|solve (in|on|for) (x) between * and *", "solve $1 from $2 to $3"),
    // ---------- chances and statistics ----------
    ("(what) (is) (the) probability|chance|odds that (at) (least) two|2 (people|students|persons) (in|of|out-of|from) (a) (room|group|class|team|party) (of|with) # (people|persons|students) share|have (a|the) (same) birthday|birthdays", "probability that two of $1 people share a birthday"),
    ("(grade|grades) average (of) # with|and weights|weighted #", "weighted average of $1 with weights $2"),
    ("(i) (got|have|scored|had) (grades|scores|marks) # (,) what|how (do|must|should) (much) (i) need|get|score (to) (get|score) on|in (the|my) (next|last|final|third|fourth|fifth) (test|exam|one) for|to (get|have) (a|an) (average) (of) # average", "what do i need on the next test for an average of $2 with $1"),
    ("(i) (got|have|scored|had) (grades|scores|marks) # (,) what|how (do|must|should) (much) (i) need|get|score (to) (get|score) on|in (the|my) (next|last|final|third|fourth|fifth) (test|exam|one) for|to (get|have) (a|an) average of #", "what do i need on the next test for an average of $2 with $1"),
    ("(a) test is # accurate (,) # of (the) (people|population) (are|is|have) (sick|infected|ill|it) (,) (i) (tested|test) positive", "bayes test $1 accurate $2 prevalence"),
    ("# people|persons|users|voters (,) (and) # prefer|choose|like|chose|picked|liked|preferred * (,) is that|this|it (statistically) significant", "binomial test $2 of $1"),
    ("(what) percentile (is) (a) z|z-score (score) (of) (=) #", "percentile of z = $1"),
    ("z|z-score (score) (of) (=) # (to|as|in) (a) percentile", "percentile of z = $1"),
    ("* # (chance|probability) (,) two|2 days|times|years (in) (a) (row|running) (*)", "($2)^2"),
    ("* # (chance|probability) (,) three|3 days|times|years (in) (a) (row|running) (*)", "($2)^3"),
    // ---------- calendar ----------
    ("if today is|was * (,) what|which (day|weekday) (of) (the) (week) (is|will) (it) (be) in # days", "$2 days after $1"),
    ("if today is|was * (,) what|which (day|weekday) (of) (the) (week) (is|will) (it) (be) # days from now|today", "$2 days after $1"),
    ("working|business days between # and #", "working days from $1 to $2"),
    ("how many weekends (are|does) (there) (have) (in) #", "number of saturdays in $1"),
    ("(my) (flight|train|bus|plane) leaves|departs|starts (at) # (and) takes|lasts|needs # (,) (what|when) (is) (the) (does|do|will) (it|we|i) (arrival|arrive|land) (time) (in) (the) (same) (timezone|zone)", "$1 plus $2"),
    ("(i) start|started|begin|work (work) (at|from) # (and|to|until) (finish|finished|end|stop|leave) (at) # with (a|an) # (min|minutes|minute|hour) break (,) (how) (many|long) (hours) (did|do) (i) (work|worked)", "$1 to $2 with a $3 min break"),
    ("how many seconds|minutes|hours|days have (i) (been) lived|alive (if) (i) (am) # (years) (old)", "$1 years in seconds"),
    ("(pregnancy) (due) date (when) (my|the) last period (was) (on|started) #", "due date last period $1"),
    // ---------- money ----------
    ("(price|total|it) (is) # including|incl|with # vat|tax|gst (,) what|how|price|net (much) (is|was) (it) (the) (price) (without|before|net|excluding) (vat|tax|gst|it)", "$1 including $2 vat"),
    ("# vat|tax|gst included in # (,) how|what|find (much|is) (the) tax|vat|gst", "$2 including $1 tax"),
    ("(a) discount|reduced|reduction from # to # (in) (percent|percentage|%)", "percent change from $1 to $2"),
    ("(my) salary (is|of) # (a|per) (month|year) (plus|with|and) (a|get) # raise|increase|rise", "$1 plus $2"),
    ("overtime # hours at # times #", "$1 * $2 * $3"),
    ("(my) rent|cost|bill|food|spending (is|of) # is|, what percent|percentage|% of (my) (salary|income|pay) #", "$1 is what percent of $2"),
    ("rent # is what percent|percentage|% of #", "$1 is what percent of $2"),
    ("(what|annual|yearly) (is) (the) (interest) rate if|when|for # becomes|grows|turns (in) (to) (into) # in #", "cagr from $1 to $2 in $3"),
    ("buy # get # free (at) # (each) (,) what|how (much) (do|for) (i) (pay) (for) #", "buy $1 get $2 free on $3 for $4"),
    // ---------- sums in words ----------
    ("add (up) (together) (all) (the) (whole|natural) numbers|integers (from) # to #", "sum of k for k = $1 to $2"),
    ("sum of (all) (the) (whole|natural) numbers|integers from # to #", "sum of k for k = $1 to $2"),
    ("(what) (is) (the) triangle|triangular number #", "$1th triangular number"),
    ("cubed root of *", "cube root of $1"),
    ("log2 (of) #", "log base 2 of $1"),
    ("# decimal", "$1 as a decimal"),
    ("factor out *", "factor $1"),
    ("perpendicular (line) to * (through|at|going-through) *", "line perpendicular to $1 through $2"),
    ("parallel (line) to * (through|at|going-through) *", "line parallel to $1 through $2"),
    ("sum of (a|the) (infinite) (geometric) series *", "sum of $1 for n = 0 to infinity"),
    ("limit (of) * * to|-> *", "limit of $1 as $2 goes to $3"),
    ("integral|integrate (of) * from|between|, * to|and *", "integral of $1 from $2 to $3"),
    ("(explain|show) (me) (how) (to|can|do) (i) (you) solve * (step-by-step|steps)", "solve $1"),
    ("(find|solve) (x) (where|for|if|when) (x) # = # mod|modulo #", "$1 = $2 mod $3"),
    ("is * the same as|equivalent-to|equal-to *", "is $1 equivalent to $2"),
    // ---------- science ----------
    ("(if) (i|you) (throw|kick|shoot|launch|fire) (a|the) (ball|stone|rock|arrow|projectile|cannonball|bullet) (at|with) # (at|and) (an) (angle) (of) # degrees (,) how far (does|will) (it) (go|fly|land|travel)", "range of a projectile $1 $2 degrees"),
    ("(how) (far|long) (does|will) (a) (the) (car) (travel|need|take) (to) (stop|braking|brake) (stopping) from # at|with #", "braking distance from $1 at $2"),
    ("pressure under|below|at|beneath # (of) (deep) (water|sea|depth) (deep)", "water pressure at $1"),
    ("(what) (is) (the) (resistor|resistance) (do) (i) (need) for a|an led (of|with) (at|with) # at|on|from #", "led resistor $2 supply $1"),
    ("image (distance) (of) (an) object (at) # from|before a|the lens with|of (a) focal length (of) #", "lens f = $2 object $1"),
    ("(a) (lens) (with) focal length (of) # (,) (an|the) object (is) (at) # (away) (from) (it) (the) (lens) (,) where|what (is) (the) (image) (distance)", "lens f = $1 object $2"),
    ("magnification (of) (a) lens (with) f|focal (length) (of|=) # (,) (and) (an) object (at|is|distance) #", "lens f = $1 object $2"),
    ("how long to heat|boil # of water with a|an # kettle|heater|cooker from # to #", "how long does a $2 kettle need for $1 water from $3 to $4"),
    ("how much (is) (left|remains) (is) (left) of # after # half lives|half-lives|halflives", "$1 / 2^$2"),
    ("(how) much rain|water is # on (a) # roof in liters|litres", "how many litres are $1 of rain on a $2 roof"),
    ("(a|an) lever (with|of) # and # (,) # load (,) (what|how) (much) (force) (is) (needed)", "$3 * $2 / $1"),
    ("pulley with # ropes # (,) what|how|find (much) (is) (the) force", "pulley with $1 ropes and weight of $2"),
    ("db|decibel gain of *x (power)", "$1 as power gain in db"),
    ("decibel|decibels|db sum (of) # (db) and|, # (db)", "add $1 dB and $2 dB"),
    ("(water) flow|flows|running (at) # (,) how long to fill (a|the) # (bathtub|tub|tank|pool|bath|bucket)", "$2 / ($1)"),
    ("torque # at # (,) (what|find) (is) (the) power", "power of $1 at $2"),
    ("gear (with) # teeth drives|drive|turns|and # teeth (gear) at #", "gears with $1 and $2 teeth at $3"),
    ("how long (would|does|will) (it) (take) (to) drive|fly|walk|go|travel to the moon at|with #", "384400 km / ($1) in days"),
    ("(country) code|prefix (or) (country) (code) for|of * (phone|calls)", "country calling code of $1"),
    ("(how) (long) (to) (does) (it) (take) (to) download|upload # at|with # mbit|mbits|mbps|megabit|megabits", "how long to download $1 at $2 Mbit/s"),
    ("(how) (long) (is) (for) # at (a) pace (of) #", "time for $1 at $2 min per km"),
    ("minimum spanning tree *", "minimum spanning tree of $1"),
    ("shortest route|way|path * from * to *", "shortest path from $2 to $3 in $1"),
    ("shortest path|way|route from|between * to|and * (,) (edges|graph) (:) *", "shortest path from $1 to $2 in $3"),
    ("(how) many games|matches (are) (there|played) in a (knockout|elimination) (tournament|cup) (with) # teams|players (knockout|elimination)", "$1 - 1"),
    ("length of (a) # (long) (ship|rocket|rod|train) at # c", "length contraction of $1 at $2 c"),
    ("wind chill (at|for|of) # (degrees|celsius) (with|and|at) # (wind|winds)", "wind chill $1 c $2"),
    ("convert # utc|gmt to *", "$1 utc in $2"),
    ("(does|will) ice float|floats (in|on) (water)", "does ice float on water"),
    // ---------- one more round ----------
    ("(what) year was (it) # years ago", "$1 years ago"),
    ("(what) (is) (the) blood type|types|group|groups of|for (a|the|my) child|baby|kid|children|kids if|when|with (the|their|my|both) parents (are|have) (blood) (type|types|group) * and *", "blood types of parents $1 and $2"),
    ("limit (of) * at #", "limit of $1 as x goes to $2"),
    ("(what|which) (is) (the) element (has|with|that) (has) (atomic) (number) # protons", "atomic number $1"),
    ("how fast (do|must|should|would) (i|you|we) (have|need) (to) run|go|jog (to) (run) (for) (a|the) * in|under #", "pace for a $1 in $2"),
    ("am i overweight|underweight|obese|fat (at|with|if) (i) (am|weigh) # (and) (i) (weigh) #", "bmi $2 $1"),
    ("(what) (is) (my) (the) max|maximum (heart) rate|pulse (at|for) (age) # (years) (old)", "maximum heart rate at age $1"),
    ("(is) (this) (a) (valid) credit card number (valid) (:) #", "is $1 a valid credit card number"),
    ("us size # men|men's|mens (shoe|shoes) (in|to) (eu|european) (size)", "us men's shoe size $1 in eu"),
    ("us size # women|women's|womens|ladies (shoe|shoes) (in|to) (eu|european) (size)", "us women's shoe size $1 in eu"),
    ("us men|men's|mens size # (shoe|shoes) (in|to) (eu|european) (size)", "us men's shoe size $1 in eu"),
    ("why (is) (does) 0! (=|equal|equals|is) (to) (1|one)", "0!"),
    ("(how) (many) * (are) (there) (is|are) (in) (there) (in) half (a|an) *", "1/2 $2 in $1"),
    ("(i) (have|got|with) # (of) * (,) (and) each|every|one|per * takes|needs|uses|requires|weighs (about) # (,) how many * (can) (could) (will) (i|we|do|it) (make|bake|get|makes)", "$1 / $4"),
    ("(if) one|a|the pipe|person|worker|painter|man|hose|tap|machine|pump * in # (hours|minutes|days) (and) (,) (the) another|other|second (pipe|person|worker|painter|man|hose|tap|machine|pump) (one) (takes|does|fills|empties|needs|can) (do) (it) (in) # (hours|minutes|days) (,) how long (does|do|will|would) (it) (take) (they|them|for) (take) (both) (work|working) together", "1/(1/$2 + 1/$3)"),
    ("scale # (drawing|map|plan|model) (,) # (is) (how) (long|much|big|far) (in) (reality|real) (life)", "scale $1 $2 in reality"),
    ("# (of) water from # to # (degrees|celsius|c) (,) how much energy|heat", "heat $1 of water from $2 to $3 c"),
    ("how long (does|will) (it) (take) (to) heat|warm|boil # (of) water with|in|using (a|an|my) # kettle|heater|boiler|stove from # to 100 (degrees|celsius|c)", "how long does a $2 kettle take to boil $1 of water from $3 c"),
    ("heat loss through (a) # (wall|window|roof) (with) (a) (u) (value) (of) # (and|with|at) # (degrees|k|c) (difference)", "$1 * $2 W/(m^2*K) * $3 K"),
    ("db|decibel (gain|loss) (of|for) #x (power)", "power gain of $1 in db"),
    ("how far does|will|would (a|the|my) car (travel|go|need) (when|while) (braking|brake|stopping|stop) from # at|with #", "($1)^2 / (2 * $2) in m"),
    ("spring constant if|when|of (a) (spring) # stretches (it|a) (spring) (by) #", "$1 * 9.80665 m/s^2 / ($2) in N/m"),
    ("pipe (inner|inside) (diameter) # (and|with) (speed|velocity) # (,) flow (rate)", "pi/4 * ($1)^2 * $2 in L/min"),
    ("aperture (diameter) (of) (a) # (lens) (at) f/#", "$1 / $2"),
    ("probability|chance (of) * is # (each|every|a|per) day (,) what about|probability|chance|is (the) (probability|chance) (of) no * for|in|on # days", "(1 - $2)^$4"),
    ("how many earths (can) (would) fit in|into|inside the sun", "volume of the sun / volume of the earth"),
    ("why (can|can't|cant|cannot) (not) (you|we|i|one) (not) (can't|cant|cannot) divide (a) (number) by zero|0", "1/0"),
    ("(how) (big) (is) (a) # (file) (download) at|with|on # (connection|internet) (,) how long", "download $1 at $2"),
    ("(definite) integral|integrate (of) * (dx) (from) # to #", "integral of $1 from $2 to $3"),
    ("what (does) (a) (map) scale (of) # (mean|means|say)", "1 cm on a map with scale $1"),
    ("(the) * of (a|every) triangle (always) meet|cross|intersect (in|at) (one|a) (single) point", "do the $1 of a triangle meet in one point"),
    ("(what) (is) (the) (side) (length) (of) (a|an|the) inscribed square in|inside (a|the) circle (with|of) (a) radius (of) (=) #", "$1 * sqrt(2)"),
    ("(what) (is) (the) side (length) of (a|an|the) square inscribed in (a|the) circle (with|of) (a) radius (of) (=) #", "$1 * sqrt(2)"),
    ("(the) (handshake) (problem) # people|persons (each) (all) shake (hands) (once) with everyone|each-other|everybody (else) (once) (,) how many handshakes", "how many handshakes with $1 people"),
    ("(what) (is) (the) probability|chance|odds of getting|being|drawing (dealt) (a) blackjack (in|with) (the) (first) (two) (cards)", "probability of blackjack"),
    ("(the) incircle (radius) of (a|the) triangle (with) (sides) *", "inradius of triangle $1"),
    ("population *", "population of $1"),
    ("capital *", "capital of $1"),
    ("how far apart are|is * and *", "distance from $1 to $2"),
    ("critical value|values (of) (a|the) t (distribution) # df|dof #", "critical value t df $1, $2"),
    ("f (distribution) critical value|values (for|with|of) # and # df|dof #", "f critical value df $1 and $2, $3"),
    ("how many laps (is|are|in|for) (a|an|one|1) mile (on|of|around) (a|the) (running) (track)", "1 mile / 400 m"),
    ("(do) (does) (the) angles of|in a|any|every triangle add|sum (up) to # (degrees|degree)", "sum of the interior angles of a triangle"),
    ("how fast (is|does) (the) iss (orbit|move|fly|go|travel|moving|flying|going)", "orbital speed at 420 km"),
    ("convert # to|in * for (the|my|an|a) oven|recipe|cake|baking|cooking", "$1 in $2"),
    ("how many * make|makes (up) #", "$2 in $1"),
    ("(my|the|a) recipe (is) (for|serves) # (people|persons) (,) but|and i cook|bake|make|need (it) for # (people|persons) (,) (it) (the) (recipe) (says|needs|uses|takes|has) *", "scale recipe for $1 people to $2 people: $3"),
    ("how many|much * (of) paint (do) (i) (need) for # if one|1|a litre|liter (does|covers|is) (enough) (for) #", "$2 / ($3 m^2/L) in L"),
    ("(what) (is) (the) circumference of a (bike|bicycle|car) wheel (with|of) (diameter) # in *", "circumference of circle with diameter $1 in $2"),
    ("(what) (is) (the) (find) missing side (of) (a) right triangle (with) hyp|hypotenuse # (and) (one) (side|leg) #", "right triangle hypotenuse $1 leg $2"),
    ("(what) (is) (the) (third) angle (of|in) (a) triangle if|when|with (the) (other) two (others) (are|angles) (are) # and #", "180 - $1 - $2"),
    ("is a triangle with sides # possible", "is there a triangle with sides $1"),
    ("(the) slope of (the|a) line through|between # and #", "slope of the line through ($1) and ($2)"),
    ("limit (of) * when|if|as|for * goes|tends|approaches (to) *", "limit of $1 as $2 goes to $3"),
    ("if # win|wins how likely is|are # win|wins (out) of|in # (games|matches)", "binomial n=$3 p=$1 k=$2"),
    ("from # to # (is) how many percent (more|less)", "percent change from $1 to $2"),
    ("how long (does) (it) (take) to download # at|with # mbit|mbits|megabit|megabits", "download $1 at $2 Mbit/s"),
    ("(what) resistor for (a|an) led # # at|on #", "led resistor $3 supply $1 $2"),
    ("two|three|four|five resistors * in parallel", "resistors $1 in parallel"),
    ("two|three|four|five resistors * in series", "resistors $1 in series"),
    ("two|three|four|five capacitors * in parallel", "capacitors $1 in parallel"),
    ("two|three|four|five capacitors * in series", "capacitors $1 in series"),
    ("what does|do * mean on a resistor", "resistor $1"),
    ("convert # to am pm|am/pm", "$1 in 12 hour format"),
    ("subnet # how many hosts|addresses|devices", "$1 how many hosts"),
    ("plot|draw|graph * together", "plot $1"),
    ("(cut|divide|split|saw|square) (a) # (long) (piece|board|rope|plank|ribbon) (of) (wood|rope|string) (in) into # (equal) parts|pieces (,) how long (is) (each) (part|piece)", "$1 / $2"),
    ("if # machines|workers|people|cats|hens take|need|make # to|for (make|build|dig|catch|lay) # * (,) how long (do|will|does) (it) (take) (for) # machines|workers|people|cats|hens (take|need) to (make|build|dig|catch|lay) # (widgets)", "$1 * $2 / $3 * $6 / $5"),
];
/// Boys and girls of one class: what the others are.
const PAIRS: [(&str, &str); 5] = [("boys", "girls"), ("men", "women"), ("male", "female"), ("adults", "children"), ("red", "blue")];

/// What a reader would take for something else, and what is meant.
pub(crate) const MEANT: &[(&str, &str)] = &[
    ("(in) how many ways (are) (there) (can|to) (i|we|you) (write|express) # (be) (written) as a|the sum of # (positive) (whole) numbers|integers", "number of partitions of $1 into exactly $2 parts"),
    ("how many (of) (the) (whole) numbers|integers (from|between) # to|and # (are) (that) (are) divisible by # and #", "how many numbers from $1 to $2 are divisible by both $3 and $4"),
    ("(a|the|on|if) (a|the) (map) (scale) (of) (is) # (and|,) # on|in the|a map (is|are|means|,) (how) (far|long|much|many) (km|metres|meters) (is|are|in) (that|it) (in) (reality|real-life|really)", "scale $1 map distance $2 real distance"),
    ("how long does|will|would (it) (a|an|the) stone|ball|rock|coin|apple|brick|object|body take|need to fall|drop (from) (down) #", "time to fall $1"),
    // A price that went up is a change and no rate of exchange
    ("(a|the|my) * went|rose|fell|dropped|increased from # to # euros|dollars|pounds|euro|€|$ (,) (what) (is) (the) (percent) (percentage) increase|decrease|change (in) (percent)", "percent change from $2 to $3"),
    ("how many calories|kcal|kilocalories does|do|has|have # kg|kilogram|kilograms (of) * have|contain at|with # kcal|calories per|a gram|g", "$3 kcal/g * $1 kg in kcal"),
    ("how many calories|kcal|kilocalories does|do|has|have # g|gram|grams (of) * have|contain at|with # kcal|calories per|a gram|g", "$3 kcal/g * $1 g in kcal"),
    ("present value of # in # years with|at # (yearly|annual) inflation", "present value of $1 due in $2 years at $3"),
    ("(*) half life (of) # days # (,) how much (is) (left) after #", "$3 with a half life of $2 days after $4"),
    ("(*) half life (of) # years # (,) how much (is) (left) after #", "$3 with a half life of $2 years after $4"),
    ("(*) half life (of) # hours # (,) how much (is) (left) after #", "$3 with a half life of $2 hours after $4"),
    ("(*) half life (of) # minutes # (,) how much (is) (left) after #", "$3 with a half life of $2 minutes after $4"),
    ("(a|the) gambler|player (has|with) # dollars|euros|pounds|coins (and) (,) bets|betting 1|one dollar|euro|pound|coin (at) (even|fair) (odds) (each-time) until (he) (has) # or broke|nothing (,) (what) (is) (the) (chance|probability) (to|of) (win|winning)", "gambler's ruin with $1 dollars, goal $2"),
    ("show (me) (a|the) mobius|moebius|möbius band|strip", "draw a mobius band"),
    ("show me (a|an|the) epicycloid", "draw an epicycloid"),
    ("show me (a|an|the) hypocycloid", "draw a hypocycloid"),
    ("show me (a|an|the) cycloid", "draw a cycloid"),
    ("show me (a|an|the) astroid", "draw an astroid"),
    ("show me (a|an|the) cardioid", "draw a cardioid"),
    ("show me (a|an|the) lemniscate", "draw a lemniscate"),
    ("gauge|gage r&r (study) (for|of) *", "gauge rr for $1"),
    ("how much power do i need to heat # l/min|litres-per-minute|liters-per-minute (of) water from # to # (degrees) (celsius|c)", "power to heat $1 l/min water from $2 to $3 degrees"),
    ("(my|a|the) * gives|delivers|uses|pours|needs # litres|liters|l per|a minute (,) how many|much litres|liters|water (does|do) (it) (i) (use|give|need) in # minutes", "$2 * $3 litres"),
    ("led (with) (a) # supply # forward voltage (and) # (,) which|what resistor", "led resistor $1 supply $2 $3"),
    ("ean 8|ean-8 check digit (of|for) #", "check digit of ean $1"),
    ("# in hex (in) python", "StringJoin[\"0x\", ToLowerCase[IntegerString[$1, 16]]]"),
    ("# in binary (in) python", "StringJoin[\"0b\", IntegerString[$1, 2]]"),
    ("word problems about|on|for|with *", "what can i practise"),
    ("what does xor|exclusive-or mean", "truth table for p xor q"),
    ("(what) (is) (the) length|perimeter (of) (the|a) cardioid r = 1 + cos(t)|cos(x)|cos(theta)|cos(θ)|cost", "length of a cardioid with a = 1"),
    ("paint covers # per litre|liter (,) (how) (much) (for) # (with|in|and) two|2 coats", "2 * ($2) / (($1)/(1 litre)) in litres"),
    ("is every|any even number|integer greater|larger|bigger than 2 the|a sum of two primes", "goldbach conjecture"),
    ("how far (away) is (the) * from the sun (now|today) in light *", "distance from the sun of $1 in light $2"),
    // The physicists read the 1 as a kilogram
    ("(what) (is) (the) angle|steepness (of) (a|an|the) slope|incline|grade|gradient|ramp|roof (of|with) 1 in # (in) (degrees)", "arctan(1/($1)) in degrees"),
    ("is|was a|the|my|this coin fair if (it) (lands|shows|comes) (up) (on) heads|tails # times (out) of|in # (tosses|flips|throws|times)", "is my coin fair $1 heads in $2"),
    ("(the) mass|weight of # (of) water", "$1 * 1 kg/l in kg"),
    ("(how) (much|many) (eggs|things|pieces|roses|rolls|bottles) (is|are) (in) # dozen (eggs|donuts|doughnuts|roses|cookies|bagels|rolls|bottles|people|pencils|apples|oranges)", "$1 * 12"),
    ("scale|convert|adapt|change (a|the|my) recipe for # (people|persons|servings) with|of|that (has|uses|needs|takes) * to|for # (people|persons|servings)", "scale recipe for $1 people to $3 people: $2"),
    ("(what) (is) (the) each interior angle (of|in) *", "interior angle of $1"),
    ("what does unicode (character) # mean", "unicode $1"),
    // "5 more than 3" is 8, but "is 5 more than 3" asks which is larger
    ("is # more|greater than #", "is $1 greater than $2"),
    ("is # less than #", "is $2 greater than $1"),
    ("(what) (is) (the) price|amount|cost|total before|without|excluding tax|vat|gst (of|if|for) (it) (is) # with|at|including|includes # (tax|vat|gst) (included)", "$1 including $2 tax"),
    ("how many words|names|items (are) (there) in|on (the|this) list (:) *", "how many items are in $1"),
    ("how many words (are) (there) (in) (the|this) sentence|text|phrase (:) *", "how many words in \"$1\""),
    ("(run|running|finish) (a|the) marathon in # (hours|h)", "pace for a marathon in $1"),
    ("what|which|how-many fraction|share|part|percent|percentage|proportion of (the|all) (people|adults|children|population) (have|has) (a|an) iq (of) over|above|more-than #", "what percent of people have an iq above $1"),
    ("what|which|how-many fraction|share|part|percent|percentage|proportion of (the|all) (people|adults|children|population) (have|has) (a|an) iq (of) under|below|less-than #", "what percent of people have an iq below $1"),
    ("how many people|persons|customers|voters|users do|should|must i|we (need|have) (to) ask|survey|poll|interview|sample for|with (a) # margin of error (at|with|and) (a) # confidence (level)", "sample size for a margin of error of $1 at $2 confidence"),
    ("how long is a triangle with (the) sides # around", "perimeter of a triangle with sides $1"),
    ("# per kg for|and (a) (child|patient|person|dog|cat) (of|weighing|with) # (,) how many|much mg|ml (is|are) (that|it)", "dose of $1 per kg for $2"),
    ("# over|in # with # drops per ml (,) (how) (many) drops per|a minute", "drip rate $1 in $2"),
    ("what|which|how speed|pace|fast (do|must|should|would) (i|we|you|one) (need|have|run) (to) (run|do|finish|go) (for|in) (a|the) half marathon in|under # (hours|h)", "pace for a half marathon in $1"),
    ("what|which|how speed|pace|fast (do|must|should|would) (i|we|you|one) (need|have|run) (to) (run|do|finish|go) (for|in) (a|the) marathon in|under # (hours|h)", "pace for a marathon in $1"),
    ("(what) (are) (the) (list) (name) (all) (the) (8|eight) planets (in) (the) (right|correct) order (from|by|of) (distance) (from|to) (the) (sun)", "the 8 closest planets to the sun"),
    ("(what) (are) (the) planets (ordered|sorted) by distance (from|to) (the) (sun)", "the 8 closest planets to the sun"),
    ("(what) (is) (the) order of (the) (8|eight) planets (from) (the) (sun)", "the 8 closest planets to the sun"),
    ("(what) percentile (is) (a) z|z-score (score) (of) (=) #", "percentile of z = $1"),
    ("how far (away) is the sun (away) (from) (the) (earth|us|here)", "distance from the earth to the sun"),
    ("(length) of a # (long) ship|rocket|rod|train at # c", "length contraction of $1 at $2 c"),
    ("(is) # a quadratic residue mod|modulo #", "solve x^2 = $1 mod $2"),
    ("(all) (the) primitive roots of|mod|modulo #", "Select[Select[Range[$1], GCD[#, $1] == 1 &], MultiplicativeOrder[#, $1] == EulerPhi[$1] &]"),
    ("(what) (is) (the) sum of (the) squares of (the) first # (natural|whole|positive) numbers|integers", "sum of k^2 from k = 1 to $1"),
    ("(what) (is) (the) sum of (the) cubes of (the) first # (natural|whole|positive) numbers|integers", "sum of k^3 from k = 1 to $1"),
    ("how many comparisons|steps does (a) binary search need|make|take (for|on|in|with) # (items|elements|entries|numbers)", "binary search steps for $1 items"),
    ("trace of the tensor|matrix #", "trace of $1"),
    ("nnt # (vs|versus|and|to) #", "number needed to treat $1 vs $2"),
    ("number needed to treat if (the) risk falls|drops|goes from # to #", "number needed to treat $2 vs $1"),
    ("(how) (many) patients|people|subjects per|in|for-each|for-every (each) group (to) detect|find|see a difference between # and # with|at (a) # power", "sample size to detect $1 vs $2 with $3 power"),
    ("sample size for a mean difference *", "sample size for a difference $1"),
    ("# on|in the other branch", "-($1)"),
    ("# mpg to|in l|litres|liters per 100 km|kilometres|kilometers", "$1 mpg in l/100km"),
    ("how much does|do # of water weigh", "$1 * 1 kg/l in kg"),
    ("how many cards (in) (a) (deck) (of) (cards) (are) (in) (a) (deck) (are) red|black", "52/2"),
    ("how many cards (in) (a) (deck) (of) (cards) (are) (in) (a) (deck) (are) hearts|spades|clubs|diamonds", "52/4"),
    ("(is) (the) euro used in *", "does $1 use the euro"),
    ("c in m/s", "speed of light in m/s"),
    ("c in km/s", "speed of light in km/s"),
    ("c in km/h", "speed of light in km/h"),
    ("c in mph", "speed of light in mph"),
    ("mpg to|in l/100km|l/100 (km) #", "$1 mpg in l/100km"),
    ("l/100km|l/100 (km) to|in mpg #", "$1 l/100km in mpg"),
    ("(recipe) (is) (for) # people|persons (uses|needs|takes|has|with|and) # (,) (and) (but) i cook|bake|make (it) (for) #", "scale recipe for $1 people to $3 people: $2"),
    // The day decides how far a planet is, and the page of the distance says how long light needs
    ("how far (away) is (the) * (away) (from) (the) (earth|us|here) (now|today) in light minutes|seconds|hours", "how far is $1 today"),
    ("how long (does|would|will) (it) (take) (sunlight|light) (take|need) (to) reach|get-to (the) earth (from) (the) (sun)", "how long does sunlight take to reach earth"),
    ("how long does|would|will light take|need to reach|get-to|travel-to * (from) (the) (earth)", "how far is $1 today"),
    ("(what) (is) (the) distance (from) (the) (earth) to|of (the) * in light minutes|seconds|hours", "how far is $1 today"),
    ("(the) abbreviation|symbol of|for (the) constellation *", "the constellation $1"),
    ("(what|which) (is) (the) assignment (problem) (of|for) *", "assignment problem $1"),
    ("(the) (fewest|least) coins|change (for|of|to) (make) # cents|cent|¢", "$1 in coins of {25, 10, 5, 1}"),
    ("(the) (smallest|fewest) (number) (of) coins (for|to) (make) # pence|pennies|p", "$1 in coins of {50, 20, 10, 5, 2, 1}"),
    ("(what) (is) (are) (the) nearest|closest (named) color|colour (name) to|of|for *", "name of the color $1"),
    // "5k in miles" is a race and no temperature
    ("(convert) (a) 5k (run|race) in|to miles|mi", "5 km in miles"),
    ("(convert) (a) 10k (run|race) in|to miles|mi", "10 km in miles"),
    ("pascal's|pascals triangle (first) # rows", "Table[Binomial[n, k], {n, 0, $1 - 1}, {k, 0, n}]"),
    ("(the) (first) # rows|lines of|in (the) pascal's|pascals triangle", "Table[Binomial[n, k], {n, 0, $1 - 1}, {k, 0, n}]"),
    // The letter, and not the word "a"
    ("(the) (letter) a in (the) nato|phonetic|spelling (phonetic|spelling) alphabet", "\"a\" in the nato alphabet"),
    // The rain changes nothing about the units, and "rain" alone is a question about the weather
    ("(how) (many) inches (of) rain|rainfall|snow is|in|are #", "$1 in inches"),
    ("(how) (many) mm|millimeters|millimetres (of) rain|rainfall|snow is|in|are #", "$1 in mm"),
    ("(what) (is) # doubled", "twice of $1"),
];
/// "quarter cup of sugar", "double the recipe 2/3 cup": a share of a unit in words, and one amount without a food, which is no recipe.
fn cook(low: &str, w: &[&str]) -> Option<String> {
    let k = (0..w.len().saturating_sub(1)).find(|k| matches!(w[*k], "quarter" | "third") && matches!(w[k + 1], "cup" | "teaspoon" | "tsp" | "tablespoon" | "tbsp" | "pound" | "lb" | "mile" | "liter" | "litre" | "inch" | "ounce" | "oz"));
    if let Some(k) = k {
        let (d, before) = (if w[k] == "quarter" { 4 } else { 3 }, k.checked_sub(1).map_or("", |b| w[b]));
        let n = match before { "a" | "one" => Some(1), "three" if d == 4 => Some(3), "two" if d == 3 => Some(2), _ => None };
        if n.is_some() || !before.starts_with(|c: char| c.is_ascii_digit()) {
            return Some([&w[..k - n.is_some() as usize], &[&format!("{}/{d}", n.unwrap_or(1)), w[k + 1]], &w[k + 2..]].concat().join(" "));
        }
    }
    // An ounce of a volume is a fluid ounce
    let volume = |u: &str| matches!(u.trim_end_matches('s'), "gallon" | "quart" | "pint" | "cup" | "litre" | "liter" | "ml" | "milliliter" | "millilitre");
    if let Some(c) = fits(low, "how many ounces|oz (are|is) (there) in *").first() {
        let c = c[0].strip_prefix("a ").or_else(|| c[0].strip_prefix("one ")).map_or(c[0].to_string(), |u| format!("1 {u}"));
        return c.split_once(' ').filter(|(n, u)| volume(u) && n.starts_with(|c: char| c.is_ascii_digit())).map(|_| format!("{c} in fl oz"));
    }
    // "teaspoons in 3 tablespoons" is no product of units and inches
    if let [u, "in", rest @ ..] = w {
        let counted = rest.first().is_some_and(|x| x.starts_with(|c: char| c.is_ascii_digit()));
        let rest = match rest { ["a" | "an" | "one", r @ ..] => [&["1"], r].concat(), _ => rest.to_vec() }.join(" ");
        if u.len() > 2 && u.chars().all(char::is_alphabetic) && quod_area::unit::unit(u).is_some() && rest.starts_with(|c: char| c.is_ascii_digit()) && quod_area::unit::read(&rest).is_some() {
            let fluid = matches!(*u, "ounce" | "ounces") && rest.split_once(' ').is_some_and(|(_, x)| volume(x));
            return (counted || fluid).then(|| format!("{rest} in {}", if fluid { "fl oz" } else { u }));
        }
    }
    // "raise from 2400 to 2550 percent": such numbers are amounts, and the percentage is what is asked for
    if let Some(c) = fits(low, "(a) (the) raise|increase|rise|change|growth|drop|decrease (in) (salary|pay|price) from # to # (in) percent|percentage|%").first() {
        let big = |x: &str| x.parse::<f64>().is_ok_and(|x| x > 100.0);
        return (big(c[0]) && big(c[1])).then(|| format!("percent change from {} to {}", c[0], c[1]));
    }
    // "5 people share 3 pizzas how much each"
    if let Some(c) = fits(low, "# people|persons|friends|kids|children|students|guests share|split # * (,) how much|many (is|does|do|for|per) each|everyone|everybody (person|one|get|gets)").first() {
        return [c[0], c[1]].iter().all(|x| x.parse::<u32>().is_ok()).then(|| format!("{} / {}", c[1], c[0]));
    }
    if let [n, "oz" | "ounces" | "ounce", "in" | "to" | "into", u] = w {
        return (volume(u) && n.starts_with(|c: char| c.is_ascii_digit())).then(|| format!("{n} fl oz in {u}"));
    }
    if let ["a", big @ ("million" | "billion" | "trillion"), "minus" | "plus" | "times", ..] = w {
        return Some([&["one", *big], &w[2..]].concat().join(" "));
    }
    if let Some(k) = w.windows(3).position(|x| x[0].starts_with("barrel") && x[1] == "of" && matches!(x[2], "oil" | "crude" | "petroleum")) {
        let one = if w[..k].last().is_some_and(|x| matches!(*x, "a" | "one" | "per")) { "1 bbl" } else { "bbl" };
        return Some([&w[..k - (one.len() > 3 && w[k - 1] != "per") as usize], &[one], &w[k + 3..]].concat().join(" "));
    }
    // "600 g pasta for 4 people how much for 7": the amount is in front of the food
    if let Some(c) = fits(low, "# for # people|persons|servings|guests (,) how much|many (is|do|would) (i|we) (need) (for) # (people|persons|servings|guests)").first() {
        let v: Vec<&str> = c[0].split(' ').collect();
        let one = if v.len() > 1 && quod_area::unit::unit(v[1]).is_some() { v[..2].join(" ") } else { v[0].to_string() };
        return [&one, c[1], c[2]].iter().all(|x| x.starts_with(|c: char| c.is_ascii_digit())).then(|| format!("{one} * {} / {}", c[2], c[1]));
    }
    // "is (3,4,5) a right triangle"
    if let Some(c) = ["(is) (a) (triangle) # (a) right|right-angled (angled) triangle", "(is) (a) triangle # right|right-angled"].iter().find_map(|p| fits(low, p).into_iter().next()) {
        let sides = c[0].trim_start_matches('(').trim_end_matches(')');
        return (sides.split([',', ' ']).filter(|x| !x.is_empty()).all(|x| x.parse::<f64>().is_ok())).then(|| format!("is a triangle with sides {sides} right"));
    }
    if let Some(c) = fits(low, "(what) (does) (the) morse (code) * mean").first().filter(|c| c[0].chars().all(|c| matches!(c, '.' | '-' | ' ' | '/' | '·' | '−'))) {
        return Some(format!("what does \"{}\" mean in morse code", c[0]));
    }
    if let Some(q) = part_of_recipe(low).or_else(|| taxed(low)) { return Some(q) }
    let c = fits(low, "double|triple|halve|half|doubling|halving|tripling (a|the|my) recipe (of|with|for|:) #").into_iter().next()?;
    let v: Vec<&str> = c[0].split(' ').collect();
    let measure = v.len() < 4 && v[..v.len() - 1].iter().all(|x| x.starts_with(|c: char| c.is_ascii_digit())) && quod_area::unit::unit(v[v.len() - 1]).is_some();
    measure.then(|| format!("{} {}", c[0], if low.starts_with('d') { "* 2" } else if low.starts_with('t') { "* 3" } else { "/ 2" }))
}
/// "A laptop costs $1200 before 8% sales tax. What is the total price"
fn taxed(low: &str) -> Option<String> {
    let c = fits(low, "(a|an|the|my) * costs|cost|is # before|plus # (sales) tax|vat|gst what|how (is|does|will|much) (is|does|will) (the|it|i) total|final|cost|pay|full (price|cost|bill|with|including) (tax)").into_iter().next()?;
    let [thing, price, tax] = c[..] else { return None };
    let number = |x: &str| x.trim_start_matches(['$', '€', '£']).starts_with(|c: char| c.is_ascii_digit());
    (thing.split(' ').count() < 4 && price.split(' ').count() < 3 && number(price) && number(tax) && tax.ends_with('%') && !tax.contains(' ')).then(|| format!("{price} plus {tax} sales tax"))
}
/// "A recipe calls for 3/4 cup of sugar. How much sugar do I need for half the recipe": one amount of one thing, and the same thing is
/// asked for
fn part_of_recipe(low: &str) -> Option<String> {
    let t = low.replace("calls for", "needs").replace("asks for", "needs").replace("to make", "for");
    for (said, to) in [("half", "half"), ("double|twice", "double"), ("triple", "triple")] {
        let c = fits(&t, &format!("(a|the|my|one|this) recipe needs|requires|uses|takes|has # how much|many * (do|does|is|are) (i|we|you|it) (need|use|take|needed) for {said} (of) (the|a|this|my) recipe")).into_iter().next();
        let Some([told, thing]) = c.as_deref() else { continue };
        let told = told.trim_end_matches(['.', ',']);
        let name = |x: &str| x.trim_end_matches('s').to_string();
        let one = !told.contains([',', '.']) && !told.split(' ').any(|w| matches!(w, "and" | "for" | "or" | "with")) && told.split(' ').filter(|w| w.contains(|c: char| c.is_ascii_digit())).count() < 3;
        return (one && told.rsplit(' ').next().map(name) == Some(name(thing))).then(|| format!("{to} the recipe: {told}"));
    }
    None
}
/// "fft of [1,2,3]": a list in square brackets behind a word, as other programs write it. The areas write {1, 2, 3}.
pub fn braces(t: &str) -> Option<String> {
    let mut depth = 0;
    let (mut outside, mut inside, mut digit) = (false, false, false);
    let mut next = t.chars().peekable();
    while let Some(c) = next.next() {
        match c {
            '[' => depth += 1,
            ']' => depth -= 1,
            _ if depth == 0 => outside |= c.is_alphabetic(),
            // No code: Sin[x] stays as it is, and rows with ; are a table, where {2 1; 1 3} would be the products 2 and 3
            _ if c.is_alphabetic() || c == ';' => return None,
            ' ' if digit && next.peek().is_some_and(|c| c.is_ascii_digit()) => return None,
            _ => inside |= c.is_ascii_digit(),
        }
        digit = c.is_ascii_digit();
    }
    (outside && inside && depth == 0 && t.contains(" [")).then(|| t.replace('[', "{").replace(']', "}"))
}
/// "[[3,0],[5,1]]" as its rows of numbers.
fn table(t: &str) -> Option<Vec<Vec<String>>> {
    let t: String = t.chars().filter(|c| *c != ' ').map(|c| match c { '{' => '[', '}' => ']', c => c }).collect();
    let v: Vec<Vec<String>> = t.strip_prefix("[[")?.strip_suffix("]]")?.split("],[").map(|r| r.split(',').map(String::from).collect()).collect();
    v.iter().all(|r| r.len() == v[0].len() && r.iter().all(|x| x.parse::<f64>().is_ok())).then_some(v)
}
/// Games, coins, limits and polynomials, as other programs and books write them down.
fn noted(t: &str) -> Option<String> {
    // Two tables are one game: what the first one gets and what the second one gets
    if let Some(c) = fits(t, "(what) (is|are|find) (the) (all) nash equilibrium|equilibria (of|for|in) (the) (game) (with) (payoffs) * and|, *").into_iter().find(|c| table(c[0]).is_some()) {
        let (a, b) = (table(c[0])?, table(c[1])?);
        return (a.len() == b.len() && a[0].len() == b[0].len()).then(|| format!("nash equilibrium of {}", a.iter().zip(&b).map(|(a, b)| a.iter().zip(b).map(|(a, b)| format!("({a},{b})")).collect::<Vec<_>>().join(",")).collect::<Vec<_>>().join(";")));
    }
    if let Some(v) = fits(t, "(value) (of) (solve) (the) (a) zero-sum (game|matrix) *").iter().find_map(|c| table(c[0])) {
        return Some(format!("value of the zero sum game {{{}}}", v.iter().map(|r| format!("{{{}}}", r.join(","))).collect::<Vec<_>>().join(",")));
    }
    if let Some(v) = fits(t, "(solve) (the) assignment (problem) *").iter().find_map(|c| table(c[0])) {
        return Some(format!("assignment problem: {}", v.iter().enumerate().take(26).map(|(k, r)| format!("{} {}", (b'a' + k as u8) as char, r.join(" "))).collect::<Vec<_>>().join(", ")));
    }
    // "change 30 with 1 15 25"
    if let Some(c) = fits(t, "(make) change # with|using|from (coins) (of) *").first() {
        let coins: Vec<&str> = c[1].split([' ', ',']).filter(|x| !x.is_empty()).collect();
        return (coins.len() > 1 && [&coins[..], &[c[0]]].concat().iter().all(|x| x.parse::<f64>().is_ok())).then(|| format!("{} in coins of {{{}}}", c[0], coins.join(", ")));
    }
    // "max 5x+4y; 6x+4y<=24; x+2y<=6"
    if let Some((goal, limits)) = t.split_once(';').filter(|x| ["max ", "min ", "maximize ", "maximise ", "minimize ", "minimise "].iter().any(|w| x.0.to_lowercase().starts_with(w))) {
        let (word, f) = goal.split_once(' ')?;
        let limits: Vec<&str> = limits.split([';', ',']).map(str::trim).filter(|x| !x.is_empty()).collect();
        return limits.iter().all(|x| x.contains(['<', '>', '=', '≤', '≥'])).then(|| format!("{} {} subject to {}", if word.to_lowercase().starts_with("max") { "maximize" } else { "minimize" }, f.trim(), limits.join(", ")));
    }
    points_of(t).or_else(|| samples(t)).or_else(|| interval(t)).or_else(|| pairs(t)).or_else(|| angles(t)).or_else(|| turbine(t)).or_else(|| real_only(t)).or_else(|| common_factor(t)).or_else(|| cells(t))
}
/// Values without commas: "regression y on x: x 1 2 3 y 2 4 5" and "anova for 3 4 5, 6 7 8, 9 10 11".
fn samples(t: &str) -> Option<String> {
    fn numbers(p: &str) -> Option<Vec<&str>> {
        let v: Vec<&str> = p.split([' ', ',']).filter(|x| !x.is_empty()).collect();
        (v.len() > 1 && v.iter().all(|x| x.parse::<f64>().is_ok())).then_some(v)
    }
    if let Some(c) = fits(t, "anova (for|of|on|with) *").first() {
        let v = c[0].split([',', ';']).map(|g| numbers(g).map(|v| format!("{{{}}}", v.join(",")))).collect::<Option<Vec<_>>>()?;
        return (v.len() > 1).then(|| format!("anova {}", v.join(", ")));
    }
    let c = fits(t, "(linear) (logistic) regression (of) (y) (on) (x) (with) x * y *").into_iter().find(|c| c.iter().all(|p| numbers(p).is_some()))?;
    let (x, y) = (numbers(c[0])?, numbers(c[1])?);
    if x.len() != y.len() { return None }
    // Of an outcome that is 0 or 1 this is the regression of odds, and not a curve through points
    Some(if !t.to_lowercase().contains("logistic") { format!("linear regression x: {}, y: {}", x.join(", "), y.join(", ")) }
        else if y.iter().all(|y| matches!(*y, "0" | "1")) { format!("LogitModelFit[Tabular[{{\"x\" -> {{{}}}, \"y\" -> {{{}}}}}], \"y\", {{\"x\"}}]", x.join(", "), y.join(", ")) }
        else { return None })
}
/// "95% confidence interval mean 50 sd 10 n 100 (z)": with (z) the scatter is that of everybody and not of the sample.
fn interval(t: &str) -> Option<String> {
    let (t, z) = match t.strip_suffix(" (z)").or(t.strip_suffix(" z")) { Some(t) => (t, "population "), None => (t, "") };
    let c = fits(t, "# (confidence) interval (for) (of) (the) (a) mean (of|=) # sd|sigma (of|=) # n (of|=) #").into_iter().find(|c| c[1..].iter().all(|x| x.parse::<f64>().is_ok()))?;
    Some(format!("{} confidence interval for mean {} with {z}standard deviation {} and n = {}", c[0], c[1], c[2], c[3]))
}
/// "linreg 1,2 2,4 3,7": pairs without brackets.
fn pairs(t: &str) -> Option<String> {
    let c = fits(t, "linreg|regression|linear-regression (of|for|through) *").into_iter().next()?;
    let v: Vec<&str> = c[0].split(' ').collect();
    let pair = |p: &&str| p.split_once(',').is_some_and(|(a, b)| a.parse::<f64>().is_ok() && b.parse::<f64>().is_ok());
    (v.len() > 1 && v.iter().all(|p| pair(p))).then(|| format!("fit a line to the points {}", v.iter().map(|p| format!("({p})")).collect::<Vec<_>>().join(", ")))
}
/// The formula of the turbine asks for the diameter, and without the word "radius" the power would be a quarter.
fn turbine(t: &str) -> Option<String> {
    let c = fits(t, "(what) (is) (the) (how) (much) power (of|from|does) (a) (wind) turbine|windmill (with) (a) # (rotor|blade) radius at|in (a) (wind) (of) # (wind)").into_iter().find(|c| c[0].contains(' '))?;
    let (n, u) = c[0].split_once(' ')?;
    Some(format!("wind turbine power {} {u} diameter {}", 2.0 * n.parse::<f64>().ok()?, c[1]))
}
/// "the angles of a triangle are x, 2x and 3x, find x"
fn angles(t: &str) -> Option<String> {
    let c = ["(the) (three) angles of|in a triangle are|measure *", "(a) triangle has|with (the) angles *"].iter().find_map(|p| fits(t, p).into_iter().next())?;
    let list = c[0].split(", find").next()?.split(" find").next()?.split(" what").next()?.trim_end_matches(',').replace(" and ", ", ").replace('°', "");
    let v: Vec<&str> = list.split(',').map(str::trim).filter(|x| !x.is_empty()).collect();
    let ok = |x: &&str| quod_engine::natural::m(x).is_ok_and(|e| e.variables().len() < 2 && !e.is_list());
    (v.len() == 3 && v.iter().all(ok) && v.iter().any(|x| x.contains(|c: char| c.is_alphabetic()))).then(|| format!("solve {} = 180", v.join(" + ")))
}
/// "all real solutions of x^3 - 2x - 5 = 0": the kernel can leave the others out, and the reader of sentences cannot.
fn real_only(t: &str) -> Option<String> {
    let c = ["(find) (what) (are) (all) (the) real solutions|roots|zeros of|to|for *", "solve * over|in (the) reals|real (numbers)", "solve * for real (x)"].iter().find_map(|p| fits(t, p).into_iter().next())?;
    let q = if c[0].contains('=') { c[0].to_string() } else { format!("{} = 0", c[0]) };
    let e = quod_engine::natural::m(&q).ok()?;
    let v = e.variables();
    (e.args_of("Equal").is_some() && v.len() == 1).then(|| format!("Solve[{e}, {}, Reals]", v[0]))
}
/// Of numbers the readers know it; of polynomials it has another name. Modulo a number the area `domains` finds it.
fn common_factor(t: &str) -> Option<String> {
    if t.contains(" mod") || t.contains(" over ") { return None }
    let c = fits(t, "(what) (is) (the) gcd|hcf|greatest-common-divisor (of) * and|, *").into_iter().find(|c| c.iter().all(|p| p.contains('^')) || c.iter().all(|p| p.contains(|c: char| c.is_ascii_digit()) && p.contains('x')))?;
    let of = |p: &str| quod_engine::natural::m(p).ok().filter(|e| !e.variables().is_empty());
    Some(format!("PolynomialGCD[{}, {}]", of(c[0])?, of(c[1])?))
}
/// "A1:A3 = 1, 2, 3; =SUM(A1:A3)*2": the cells first and the formula behind them.
fn cells(t: &str) -> Option<String> {
    let (a, f) = t.split_once(';')?;
    let (f, cell) = (f.trim(), a.split_once('=')?.0.trim());
    (f.starts_with('=') && !f.contains(';') && cell.starts_with(|c: char| c.is_ascii_alphabetic()) && cell.ends_with(|c: char| c.is_ascii_digit())).then(|| format!("{f} for {}", a.trim()))
}
/// "polynomial of degree 3 through (0,0), (1,1), (2,8), (3,27)" and "polyfit (0,0) (1,2) (2,8) degree 2"
fn points_of(t: &str) -> Option<String> {
    let apart = |p: &str| p.replace(") (", "), (").replace(")(", "), (").replace("),(", "), (");
    let points = |p: &str| p.starts_with('(') && p.ends_with(')') && p.contains(',');
    let few = |d: &str| d.parse::<usize>().ok().filter(|d| (1..12).contains(d));
    if let Some(c) = fits(t, "(find|what) (is) (the|a) polynomial of|with degree # (passing|going|that) (goes) through|for|to (the) (points) *").into_iter().find(|c| points(c[1])) {
        // Any other number of points leaves coefficients open, or is a fit
        return few(c[0]).filter(|d| c[1].matches('(').count() == d + 1).map(|_| format!("polynomial through {}", apart(c[1])));
    }
    let fit = |d: usize, p: &str| match d { 1 => format!("fit a line to the points {}", apart(p)), _ => format!("fit a polynomial of degree {d} to the points {}", apart(p)) };
    for (p, d, at) in [("polyfit (of) (degree) # (to|for|on) *", 0, 1), ("polyfit (of|to|for|on) * (with|of) (degree|order|deg) #", 1, 0)] {
        if let Some((d, c)) = fits(t, p).into_iter().filter(|c| points(c[at])).find_map(|c| Some((few(c[d])?, c))) {
            return Some(fit(d, c[at]));
        }
    }
    fits(t, "lagrange (polynomial|interpolation) (of|for|through) (the) (points) *").into_iter().find(|c| points(c[0])).map(|c| format!("interpolating polynomial {}", apart(c[0])))
}
/// Numbers of one list, and what is then done to the whole: "sum of 1 2 3 divided by 2", "average of 4 8 times 3".
fn whole_list(low: &str) -> Option<String> {
    let c = fits(low, "(what) (is) (the) sum|total|average|mean|product of * times|plus|minus|divided-by|multiplied-by|x *").into_iter().chain(fits(low, "* sum|total|average|mean|product times|plus|minus|divided-by|multiplied-by|x *")).find(|c| c[1].parse::<f64>().is_ok())?;
    let v: Vec<&str> = c[0].trim_matches(['{', '}', '[', ']', '(', ')']).split([' ', ',']).filter(|x| !x.is_empty() && *x != "and").collect();
    let all = v.len() > 1 && v.iter().all(|x| x.parse::<f64>().is_ok());
    let op = [(" times ", "*"), (" plus ", "+"), (" minus ", "-"), (" divided by ", "/"), (" multiplied by ", "*"), (" x ", "*")].iter().find(|o| low.contains(o.0))?.1;
    let (sum, count) = (v.join(" + "), v.len());
    // Of "the sum of 5 and 3 times 2" nobody can tell where it ends
    let open = v.len() == 2 && !low.contains(['{', '[', '(']);
    match () {
        _ if !all => None,
        _ if ["average", "mean"].iter().any(|w| low.contains(w)) => Some(format!("({sum})/{count} {op} {}", c[1])),
        _ if low.contains("product") => Some(format!("{} {op} {}", v.join(" * "), c[1])),
        _ if open => None,
        _ => Some(format!("({sum}) {op} {}", c[1])),
    }
}
const MONTHS: [&str; 12] = ["jan", "feb", "mar", "apr", "may", "jun", "jul", "aug", "sep", "oct", "nov", "dec"];
/// "between 3 and 7 may 2027" and "from may 3 to 7": the month belongs to both days. "3 dozen plus 5" is 36 plus 5.
fn shared(low: &str, w: &[&str]) -> Option<String> {
    let day = |x: &str| x.trim_end_matches(|c: char| c.is_ascii_alphabetic()).parse::<u8>().is_ok_and(|d| (1..32).contains(&d)) && x.len() < 5;
    let month = |x: &str| x.len() > 2 && MONTHS.iter().any(|m| x.to_lowercase().starts_with(m)) && x.chars().all(char::is_alphabetic) && x.len() < 10;
    let join = |x: &str| matches!(x, "and" | "to" | "until" | "till" | "-" | "through");
    // "from may 3 to 7 2027"
    if let Some(k) = (1..w.len().saturating_sub(3)).find(|k| matches!(w[k - 1], "between" | "from") && month(w[*k]) && day(w[k + 1]) && join(w[k + 2]) && day(w[k + 3])) {
        let year = w.get(k + 4).filter(|y| y.len() == 4 && y.parse::<u16>().is_ok());
        return Some([&w[..k + 2], year.map_or(&[][..], std::slice::from_ref), &w[k + 2..k + 3], &w[k..k + 1], &w[k + 3..]].concat().join(" "));
    }
    if let Some(k) = (1..w.len().saturating_sub(3)).find(|k| matches!(w[k - 1], "between" | "from") && day(w[*k]) && join(w[k + 1]) && day(w[k + 2]) && month(w[k + 3])) {
        let year = w.get(k + 4).filter(|y| y.len() == 4 && y.parse::<u16>().is_ok());
        let of = [vec![w[k + 3]], year.map(|y| vec![*y]).unwrap_or_default()].concat();
        return Some([&w[..=k], &of, &w[k + 1..]].concat().join(" "));
    }
    let c = fits(low, "(what) (is) (how) (much|many) (is) # dozen (plus|minus|times|+|-|*) (*)").into_iter().find(|c| c[0].parse::<f64>().is_ok() && c[1].split(' ').next().is_some_and(|x| x.parse::<f64>().is_ok()))?;
    let op = w.iter().skip_while(|x| !x.eq_ignore_ascii_case("dozen")).nth(1).filter(|x| matches!(**x, "plus" | "minus" | "times" | "+" | "-" | "*"))?;
    Some(format!("{} * 12 {op} {}", c[0], c[1]))
}
/// Questions that are a statement in other words.
pub(crate) const CLAIMS: &[(&str, &str)] = &[
    ("(is) the square of every|any|each|a number (always) bigger|larger|greater than the number (itself)", "is x^2 > x for all real numbers x"),
    ("is the|this argument valid *", "is the argument \"$1\" valid"),
    ("(prove|show|is) (that) (is) every even (whole|natural) number|integer (is) (always) (the) sum of two odd numbers|integers", "for every whole number n: if n is even then n - 1 is odd"),
    ("is (the) sum of (the) first n odd numbers (always) (a) (perfect) square (number)", "1+3+5+...+(2n-1) = n^2"),
    ("is 1 + 3 + 5 + * + * (always) (a) (perfect) square (number)", "1+3+5+...+(2n-1) = n^2"),
    ("does * hold|work for|with all|every|any (real) (number|numbers|x|value|values) (of) (x)", "$1 for all x"),
    ("does|do every|each|any number (always) have|has a bigger|larger|greater prime (number)", "prove that there are infinitely many primes"),
];
/// A question that is a statement or an argument in other words, and what the other words leave unsaid.
pub fn claimed(t: &str) -> Option<Said> {
    let note = |q: &str| q.ends_with("then n - 1 is odd").then(|| "An even n is the sum of 1 and n - 1, and 1 is odd: so it is enough that n - 1 is odd too. Below 2 one of the two is not positive, as in 0 = 1 + (-1)".to_string());
    claim(t).map(|mut q| { q.notes.extend(note(&q.text)); q }).or_else(|| logic(t).map(Said::from)).or_else(|| crate::argue::read(t).map(Said::from)).map(|q| q.by("claimed", ""))
}
/// "if p or q, and not q, does p follow" and "show that p -> q and not p or q are equivalent", with letters for statements
fn logic(t: &str) -> Option<String> {
    let t = t.trim().trim_end_matches(['?', '.', ' ']);
    // Is the argument "p or q, not p, therefore q" valid?
    let quoted = ["is the argument ", "is this argument valid: ", "is this valid: ", "is this argument right: "].iter().find_map(|h| t.get(..h.len()).filter(|x| x.eq_ignore_ascii_case(h)).map(|_| &t[h.len()..]));
    let t = quoted.map_or(t, |q| q.trim_end_matches(" valid").trim_end_matches(" right").trim_matches(['"', '\u{201c}', '\u{201d}', ' ']));
    if quoted.is_some() && t.contains("therefore ") { return Some(t.replace(", ", "; ").replace(";;", ";")) }
    let letters = |x: &str| x.split([' ', '(', ')', ',']).filter(|w| !w.is_empty()).all(|w| matches!(w, "p" | "q" | "r" | "s" | "not" | "and" | "or" | "xor" | "implies" | "iff" | "->" | "<->" | "=>" | "<=>" | "if" | "then" | "~" | "!p" | "!q" | "!r"));
    if let Some((all, last)) = t.strip_prefix("if ").and_then(|r| r.rsplit_once(" does ").or_else(|| r.rsplit_once(" do "))).and_then(|(a, l)| Some((a.trim_end_matches([',', ' ']), l.strip_suffix(" follow")?))) {
        return (letters(all) && letters(last) && all.contains(',')).then(|| format!("{}; therefore {last}", all.replace(", and ", "; ").replace(", ", "; ")));
    }
    let c = fits(t, "(show|prove) (that) * and|is|are * are|is|to (logically) equivalent").into_iter().find(|c| c.iter().all(|x| letters(x) && x.contains(' ')))?;
    Some(format!("are {} and {} equivalent", c[0], c[1]))
}
/// "two odd numbers have an even sum": a statement in the words that the prover knows.
fn claim(t: &str) -> Option<Said> {
    let t = t.trim().trim_end_matches(['?', '.', ' ']);
    let parity = |x: &str| matches!(&x.to_lowercase()[..], "odd" | "even");
    if let Some(c) = fits(t, "(do|does) (any) two * numbers|integers (always) have|has|make|give (a|an) * sum|product").into_iter().find(|c| c.iter().all(|x| parity(x))) {
        return Some(format!("the {} of two {} numbers is {}", if t.to_lowercase().ends_with("sum") { "sum" } else { "product" }, c[0], c[1]).into());
    }
    if let Some(q) = CLAIMS.iter().find_map(|(p, to)| fits(t, p).first().map(|c| Said::from(filled(to, c)).by("claims", p))) { return Some(q) }
    // "is every prime odd", "are all multiples of 6 even": what is said of them begins after the noun or its number
    for (p, all, is) in [("is every|each *", "every", "is"), ("are all *", "all", "are")] {
        const SAYS: [&str; 16] = ["odd", "even", "prime", "composite", "positive", "negative", "divisible", "greater", "less", "larger", "smaller", "rational", "irrational", "a", "an", "at"];
        let Some(r) = fits(t, p).first().map(|c| c[0].to_lowercase()) else { continue };
        let w: Vec<&str> = r.split(' ').collect();
        let starts: Vec<usize> = (1..w.len()).filter(|k| SAYS.contains(&w[*k])).collect();
        let noun = |x: &str| x.bytes().all(|b| b.is_ascii_digit()) || ["number", "integer", "prime", "square", "cube"].contains(&x.trim_end_matches('s'));
        if let Some(k) = starts.iter().find(|k| noun(w[**k - 1])).or(starts.last()) {
            return Some(format!("{all} {} {is} {}", w[..*k].join(" "), w[*k..].join(" ")).into());
        }
    }
    fits(t, "is (the) * of two * numbers|integers (always) *").into_iter().find(|c| matches!(c[0], "sum" | "product") && parity(c[1]) && parity(c[2])).map(|c| format!("the {} of two {} numbers is {}", c[0], c[1], c[2]).into())
}
pub fn meant(t: &str) -> Option<Said> {
    // The place of a number begins with the number, if it can: "4 m" and "35", and not "4" and "m and pitch 35"
    let neat = |p: &str, c: &[&str]| p.split(' ').filter(|x| x.contains(['#', '*'])).zip(c).all(|(x, v)| !x.contains('#') || !v.starts_with(char::is_alphabetic));
    unlisted(t).map(Said::from).or_else(|| MEANT.iter().find_map(|(p, to)| { let v = fits(t, p); v.iter().find(|c| neat(p, c)).or(v.first()).map(|c| Said::from(filled(to, c)).by("meant", p)) }))
}
/// "sum of {{1, 2}, {3, 4}} and {{5, 6}, {7, 8}}" is taken entry by entry, and no row is added to the next one.
fn matrices(t: &str) -> Option<String> {
    let c = fits(t, "(what) (is) (the) sum|difference of|between (the) (two) (matrices) * and *").into_iter().find(|c| c.iter().all(|m| m.starts_with("{{") && m.ends_with("}}")))?;
    Some(if t.to_lowercase().contains("sum of") { format!("{} + {}", c[0], c[1]) } else { format!("{} + (-1) * {}", c[0], c[1]) })
}
/// The age by carbon 14. A half-life that is told goes with it, also in round brackets.
fn bone(t: &str) -> Option<String> {
    ["carbon|c 14", "c14|c-14|carbon-14"].iter().find_map(|c| {
        let c = fits(t, &format!("how old is|are (a|an|the) * with|that-has|which-has # of (its|the|their) {c} left|remaining (*)")).into_iter().next()?;
        let rest = c.get(2).map_or("", |r| r.trim_matches(['(', ')', ',', ' ']));
        Some(format!("carbon dating with {} is left {rest}", c[1]).trim_end().to_string())
    })
}
/// A power, a square and a cube of numbers, and not of a circuit or a figure.
fn power(t: &str) -> Option<String> {
    let whole = |w: &str| !w.is_empty() && w.bytes().all(|c| c.is_ascii_digit() || c == b',' ) && w.split(',').skip(1).all(|p| p.len() == 3);
    if let Some(c) = fits(t, "is # a|an (integer|whole|exact|perfect) power of #").into_iter().find(|c| whole(c[0]) && whole(c[1])) { return Some(format!("is {} an exact power of {}", c[0], c[1])) }
    ["square", "cube"].iter().find_map(|k| fits(t, &format!("is # a {k}")).into_iter().find(|c| whole(c[0])).map(|c| format!("is {} a perfect {k}", c[0])))
}
/// Balls in boxes where the balls can be told apart and the boxes cannot, or neither of them.
fn boxes(t: &str) -> Option<String> {
    let c = fits(t, "(in) (how) (many) (number) (of) ways (are) (there) (can) (to) (you|i|we) (put|place|distribute|divide|sort|share) # * balls|objects|things|items|toys|marbles|books (be) (put|placed|distributed) (into|in|among|to) # * boxes|bins|bags|piles|boxes|groups|urns (*)").into_iter().next()?;
    let same = |w: &str| ["identical", "indistinguishable", "equal", "alike", "same", "unlabelled", "unlabeled"].contains(&w);
    let apart = ["distinct", "different", "distinguishable", "labelled", "labeled", "numbered"].contains(&c[1]);
    let (n, k) = (c[0].parse::<u32>().ok()?, c[2].parse::<u32>().ok()?);
    if !same(c[3]) || !(apart || same(c[1])) || n > 200 || k > 200 { return None }
    let full = match c[4] { "" | "if boxes can be empty" | "if boxes may be empty" | "with empty boxes allowed" | "empty boxes allowed" => false, "if no box is empty" | "with no box empty" | "so that no box is empty" | "no box empty" | "no empty boxes" | "with no empty boxes" | "if no box may be empty" | "if no box can be empty" | "with at least one in each" | "with at least one in each box" => true, _ => return None };
    Some(match (apart, full) {
        (true, true) => format!("StirlingS2[{n}, {k}]"),
        (true, false) => format!("Sum[StirlingS2[{n}, j], {{j, 0, {k}}}]"),
        (false, true) => format!("Length[IntegerPartitions[{n}, {{{k}}}]]"),
        (false, false) => format!("Length[IntegerPartitions[{n}, {k}]]"),
    })
}
/// "how many 7s are in the numbers from 1 to 100": the digit is counted, and not the number 7. And one edge of a graph, "2-4".
fn sevens(t: &str) -> Option<String> {
    let range = |a: &str, b: &str| Some((a.parse::<u32>().ok()?, b.parse::<u32>().ok()?)).filter(|(a, b)| a <= b && *b <= 1_000_000);
    let digit = |w: &str| w.trim_end_matches(['s', '\'', '\u{2019}']).parse::<u32>().ok().filter(|d| *d < 10);
    for p in ["how many # (are) (there) (in) (the) (whole) (numbers) (from|between) # to|and #", "how often|many (times) (does|do|is) (the) (digit|number|figure) # (appear|occur|used|written|appears|occurs) (in) (the) (numbers) from|between # to|and #", "how many (times) (do) (you|i|we) (write|use) (the) digit # (when|in) (writing|counting) (the) (numbers) from # to #"] {
        let plural = |w: &str| !p.starts_with("how many # (are)") || w.ends_with('s');
        if let Some((d, (a, b))) = fits(t, p).iter().find_map(|c| Some((digit(c[0]).filter(|_| plural(c[0]))?, range(c[1], c[2])?))) { return Some(format!("Total[DigitCount[Range[{a}, {b}], 10, {d}]]")) }
    }
    let c = fits(t, "how many colours|colors (do) (i|we|you) (need) (are) (needed) for (the) (graph) #").into_iter().next()?;
    let (a, b) = c[0].split_once('-')?;
    (a != b && [a, b].iter().all(|x| !x.is_empty() && x.bytes().all(|c| c.is_ascii_digit()))).then(|| format!("ChromaticNumber[Graph[{{{a} <-> {b}}}]]"))
}
/// What no pattern can say
fn unlisted(t: &str) -> Option<String> {
    let (low, w) = (t.to_lowercase(), t.split(' ').collect::<Vec<_>>());
    if let Some(q) = noted(t).or_else(|| matrices(t)).or_else(|| boxes(&low)).or_else(|| sevens(t)).or_else(|| power(&low)).or_else(|| bone(t)).or_else(|| whole_list(&low)).or_else(|| shared(&low, &w)) {
        return Some(q);
    }
    let one = |x: &str| x.chars().count() == 1 && x.chars().all(char::is_alphabetic);
    // "binary of the letter A" is about the letter and not about the words
    if let Some(k) = w.iter().position(|x| *x == "letter").filter(|k| w.get(k + 1).is_some_and(|x| one(x)) && low.contains("binary") && w.len() < 9) {
        return Some(format!("\"{}\" in binary", w[k + 1]));
    }
    if let Some(q) = cook(&low, &w) {
        return Some(q);
    }
    if let Some(q) = einstein(&low).or_else(|| dice(&low)).or_else(|| planet(&low)).or_else(|| signed(t)).or_else(|| known_graph(t)) {
        return Some(q);
    }
    // "1/3 of 90 minus 5": the share is taken of the number that stands next to it, as with 20% of 90 minus 5
    let w = match w[..] {
        ["a" | "one", p, ..] if p.starts_with("third") || p.starts_with("quarter") => [&[if p.starts_with('t') { "1/3" } else { "1/4" }], &w[2..]].concat(),
        ["two", "thirds", ..] => [&["2/3"], &w[2..]].concat(),
        ["three", "quarters", ..] => [&["3/4"], &w[2..]].concat(),
        _ => w,
    };
    if let [a, "of", n, op, ..] = w[..] {
        let digits = |x: &str| x.parse::<u32>().is_ok();
        let share = if a == "half" { "1/2" } else { a };
        if share.split_once('/').is_some_and(|(a, b)| digits(a) && digits(b)) && n.parse::<f64>().is_ok() && matches!(op, "+" | "-" | "plus" | "minus") && w.len() > 4 {
            return Some(format!("({share})*{n} {}", w[3..].join(" ")));
        }
    }
    // "grams of butter in a stick" and "grams in a stick of butter" ask the same
    if let Some(c) = fits(&low, "(how) (many) * of * in|per a|an|one stick|cup|tablespoon|teaspoon|tbsp|tsp|pint").into_iter().find(|c| quod_area::unit::unit(c[0]).is_some()) {
        return Some(format!("1 {} {} in {}", w.last()?, c[1], c[0]));
    }
    // With several equations the word at the end belongs to all of them, and the x at the beginning to the first
    if let Some(c) = fits(t, "(find|solve) (x) where|for|if|when # = # mod|modulo #").into_iter().chain(fits(t, "solve # = # mod|modulo #")).find(|c| c[0].contains(char::is_alphabetic) && c.iter().all(|x| !x.contains(','))) {
        return Some(format!("{} = {} mod {}", c[0], c[1], c[2]));
    }
    if low.ends_with(" in columns") && low.contains(',') && low.contains(" + ") { return Some(format!("{} written addition", &t[..t.len() - 11])) }
    if low.starts_with("solve ") && low.contains(" mod ") && t.contains(',') && t.matches('=').count() > 1 {
        let rest = t[6..].trim_start_matches("the system ").trim_start_matches("system ");
        // Each with a modulus of its own
        if rest.split(',').all(|p| p.contains('=') && p.contains(" mod ")) { return Some(rest.to_string()) }
        if rest.len() + 6 < t.len() { return Some(format!("solve {rest}")) }
    }
    // "32 mpg in litres per 100 km (US gallons)": whose gallon it is stands behind
    if let Some((k, w, whose)) = [("(us gallons)", "us"), ("(us gallon)", "us"), ("(us)", "us"), ("(uk gallons)", "uk"), ("(imperial gallons)", "uk"), ("(uk)", "uk"), ("(imperial)", "uk")].iter().find_map(|(w, u)| Some((low.find(w)?, w, u))).filter(|_| low.is_ascii() && low.contains(" mpg") && low.contains("100")) {
        return Some(format!("{}{}", &low[..k], &low[k + w.len()..]).replace(" mpg", &format!(" mpg {whose}")).split_whitespace().collect::<Vec<_>>().join(" "));
    }
    if let Some(c) = fits(t, "* expand|expanded").first().filter(|c| c[0].contains(['(', '^'])) {
        return Some(format!("expand {}", c[0]));
    }
    if let Some(n) = low.strip_suffix(" ean").filter(|n| n.len() > 6 && n.bytes().all(|b| b.is_ascii_digit())) { return Some(format!("is {n} a valid ean")) }
    // "is a square always a rectangle"
    if let Some(c) = fits(t, "is a|an|the * always|really a|an *").into_iter().find(|c| c.iter().all(|x| x.chars().all(char::is_alphabetic))) {
        return Some(format!("is a {} a {}", c[0], c[1]));
    }
    None
}
const GRAVEL: &str = "The weight depends on the material and how wet it is. Quod can give the volume, as in \"volume of a box 20 m by 3 m by 10 cm\"; the seller says how much a cubic metre weighs.";
/// Questions that no wording can answer, with the reason and what can be asked in their place.
const TASTE: &str = "Which one is the best is a matter of taste, and Quod does not judge. What is measured or counted can be asked: \"longest river\", \"films of 1994\" or \"most populous countries\".";
const TAX: &str = "The tax on an income cannot be worked out here: every country has rules of its own, and they change every year.";
const SLEEP: &str = "A mistake here could hurt somebody, so what a body needs every day stays off until a doctor or a nurse has read it.";
const SPEED: &str = "Say how fast it goes, as in \"time for 45 km at 90 km/h\".";
const NOW: &str = "Say what time it is now, as in \"14:20 to 18:00\".";
const RATIO: &str = "This can be a ratio, a scale, a time or a range of numbers. Write what is meant, as in \"60 / 5\", \"divide 60 in the ratio 1:5\", \"4 cm on a map 1:50000\" or \"Range[1, 5]\".";
const HINTS: &[(&str, &str)] = &[
    ("p value|p-value of the slope (in|of|for) *", "The p value of a slope is not worked out from the numbers here. The line itself is: \"linear regression (1,2),(2,3),(3,5)\". With its slope and standard error this works: \"p value of t = 2.12 with 3 degrees of freedom\"."),
    ("volume of a|an|the|my stl (file|model|mesh)", "No file can be read here. The volume of a named solid can be asked, as in \"volume of a cone with radius 3 and height 5\"."),
    ("(what) (is) (the) polar equation of|for a|the rose (curve)", "A rose with k petals, or 2 k where k is even, is r = cos(k t). It can be drawn: \"plot r = cos(3 t)\"."),
    ("(who|what|which|whats|what's) (is|are|was|were) (the) best|greatest|worst|coolest|funniest|prettiest|nicest (*) film|movie|song|singer|band|album|book|novel|game|player|footballer|team|country|city|food|car|phone|language|actor|actress|painter|joke|laptop|restaurant|place|sport|pizza|coffee|hotel|school (*)", TASTE),
    ("(who|what|which) (is|are|was|were) (the) best|greatest|worst * ever|in-the-world|of-all-time|ever-made", TASTE),
    ("(how) (much|many) (hours|litres|liters|glasses|cups) (of) sleep|water|protein|exercise (do|does|should) (i|we|you|a|an) (*) need|get|drink|eat|sleep (*)", SLEEP),
    ("how long|much (time) until|till|to #", NOW),
    ("time until|till|to #", NOW),
    ("how long|much (time) until|till # am|pm", NOW),
    ("(how) (much) (income) tax (do|will|would|should) (i|we|you) (have|need) (to) (pay|owe) (on|for|with) (a) (salary|income) (of) # (*)", TAX),
    ("(what) (is|will|would) (my|the) (be) (my) (the) take-home|net|after-tax (pay|salary|income) (on|for|of|from|with) # (*)", TAX),
    ("(how) (many) (bags|sacks) (of) cement (do|does) (i|we) (need) *", "That depends on the mix and on what a bag holds. Quod can say how much concrete it is, as in \"how much concrete for a slab 4 m by 3 m by 10 cm\"."),
    ("(how) (many|much) (rolls) (of) wallpaper (do) (i|we) (need) (for) (a) (room) (of) (*)", "Say how long, wide and high the room is, as in \"how much wallpaper for a room 4 x 5 m 2.5 m high\"."),
    ("(how) (much) paint (do) (i|we) (need) (for|to) (paint) (a|the|my) # by|x # room|wall|walls", "Say in which unit the room was measured, as in \"how much paint for a 4 x 5 m room\"."),
    ("(the) line|curve (of) (best) (fit) through|for|of|to (only) one|a|1|single (single) point (*)", "One point settles no line: a line goes through it in every direction. Two points or more are needed, as in \"line through (1, 2) and (3, 5)\"."),
    ("# hectare|hectares|acre|acres|m2 (in|to) football|soccer (fields|pitches)", "Football fields have no fixed size. With the size of one it can be worked out: \"1 hectare / (105 m * 68 m)\"."),
    ("(how) (many) km|miles|kilometers|kilometres|far (is|are) (in) # steps", "That depends on how long a step is. With its length it can be worked out: \"10000 * 75 cm in km\"."),
    ("(what) (is) (the) (big) (o) (time) (complexity) of * search|sort", "Quod has no table of algorithms and how long they take."),
    ("is (my|the|this|a) (*) chicken|turkey|meat|beef|pork|fish|burger|egg|steak (*) cooked|done|safe (enough|through) (*)", "Quod cannot see it, and undercooked meat is a danger. Go by a meat thermometer and the label on the package."),
    ("can|will|would (a|the|this|my) beam|shelf|joist|plank|floor|roof hold|carry|support|take|bear *", "That needs safety factors, the joints and how long the load stays, and is for people who are answerable for it. For a load that you name, Quod works out stress and deflection, as in \"simply supported beam 3 m with 1 kN in the middle\"."),
    ("is * a|an comedy|tragedy|thriller|drama|romance|western|horror (film|movie|play|book)", "Quod has no table that says of what sort a work is."),
    ("who plays|played *", "Quod knows who plays in a film but not which part, as in \"cast of skyfall\"."),
    ("who plays|played * in *", "Quod knows who plays in a film but not which part, as in \"cast of skyfall\"."),
    ("does|do|can * cause *", "Quod works with figures and cannot weigh the studies on what causes what. With the numbers of a study it can say how much larger a risk is, as in \"relative risk 20 of 100 vs 10 of 100\"."),
    ("who|what will win *", "Nobody can know that, and Quod has no live data."),
    ("* calculator|solver", "This is a calculator already: type the whole question with its numbers, such as \"bmi 80 kg 1.80 m\" or \"loan 10000 at 5% for 3 years\"."),
    ("how long (does|do|should|must) (it|i|you|we) (take) (to) boil|cook|bake|steam|fry|roast (a|an|the|my) (hard|soft|boiled|fresh) egg|eggs|pasta|spaghetti|rice|potatoes|potato|bread|pizza|cake (for|in|at) (*)", "Quod has no table of cooking times. The package or the recipe says how long."),
    ("(what) (is) (the) chance|probability of rain|snow (today|tomorrow|tonight|now) (in|for|at) (*)", "Quod has no live data and so no weather of today."),
    ("(will) (there|it) (be) (going) (to) rain|snow|sun|sunny|storm today|tomorrow|tonight (in|for|at) (*)", "Quod has no live data and so no weather of today."),
    ("(how) (long|much|many) (time|hours|minutes) (is) (it) until|till|to midnight|noon", NOW),
    ("who (will|is) (going) (to) (be) (win) (the) next president|chancellor|prime-minister|pope|king|election", "Nobody can know that, and Quod has no table of elections. It knows who held an office: \"presidents of the usa\"."),
    ("(saving|save|putting|investing|invest) # a|per|every|each week for # years at #", "Regular saving is worked out by the month here. Something every week is 52 times that in a year, so multiply by 52 and divide by 12: \"saving 200 a month for 10 years at 4%\"."),
    ("(what) (is) (a) (the) normal|good|healthy blood pressure", "A mistake here could hurt somebody, so the classes of blood pressure stay off until a doctor or a nurse has read them."),
    ("how many calories should|do|must i|you|we (need|eat|to) (to) (eat|a|per|each|every|day|daily|lose|weight) (*)", "A mistake here could hurt somebody, so the energy that a body needs stays off until a doctor or a nurse has read it. The energy of a food can be asked: \"calories in 2 eggs\"."),
    ("calorie|calories needs|need|requirement|requirements (of|for|per) *", "A mistake here could hurt somebody, so the energy that a body needs stays off until a doctor or a nurse has read it. The energy of a food can be asked: \"calories in 2 eggs\"."),
    ("(how) (long) (is) (a|the) flight time|duration|length (from|between) *", "Quod has no timetables of flights. It knows how far places are apart, as in \"distance from london to new york\"."),
    ("(the) weather|forecast (in|for|at) (*)", "Quod has no live data and so no weather of today. It knows the usual climate: \"average temperature in rome in july\"."),
    ("* stock|share price (today|now)", "Quod has no live data and so no prices of shares."),
    ("(my) dog|cat (is) # how old (is) (he|she|it|that) (in) (human) (years)", "There is no rule that turns the age of a dog or a cat into human years: it depends on the size and the breed. \"How long does a dog live\" can be answered."),
    ("gravel|sand|soil|mulch|topsoil * tons|tonnes|kg", GRAVEL),
    ("* gravel|sand|soil|mulch|topsoil * tons|tonnes|kg", GRAVEL),
    ("(how) (to) cook|roast|bake (a) # turkey|chicken|beef|roast|pork|ham (how) (long)", "Quod has no table of cooking times, because undercooked meat is a danger. Go by a meat thermometer and the label on the package."),
    ("why is|are|do|does|did|was|were * (*)", "Quod works with figures, formulas and facts, and has no texts that say why something is as it is. What can be counted or measured about it can be asked."),
    ("(write|give|make) (me) (a) regex|regular-expression for|to|that *", "Quod does not write regular expressions."),
    ("is (the) * (in|part-of|a-member-of) (the) nato", "Quod has no table of the members of NATO. It knows who is in the European Union: \"is norway in the eu\"."),
    ("is|are every|all|each * a|an|also (*)", "Quod has no reader for statements about all things of a kind. One thing can be asked: \"is 7 prime\"."),
    ("how many * are-there|live|are-living in *", "Quod counts people and what is on its lists, and has no count of these. \"Population of germany\" can be asked."),
    ("how many people died|were-killed (in|from|of) (the) *", "Quod has no table of how many people died of something."),
    ("qr (code) (of|for|with) my *", "Write the text itself, as in \"qr code of hello\". Quod does not know it."),
    ("(how) (many) (kg|kilos|kilograms|tons|tonnes) is|are|in (in) (a|one|1) cubic|m3|m^3 (metre|meter|yard|foot) (of) gravel|sand|soil|mulch|topsoil", GRAVEL),
    ("(what) (is) (the) weight|mass (of) (a|one|1) (cubic) metre|meter|m3|yard (of) gravel|sand|soil|mulch|topsoil", GRAVEL),
    ("stairs|staircase|steps (for) (a) (height) (of) # (how) (many) (steps)", "That depends on how high one step is. With its height it can be worked out: \"2.8 m / 17.5 cm\"."),
    ("(the) ampoule|vial|syringe|infusion|drip *", "A mistake here could hurt somebody, so doses and drips stay off until a doctor or a nurse has read them."),
    ("short (circuit) (current) (of) (a|the) # battery|cell (*)", "That depends on the resistance inside of the battery. With it the current can be worked out: \"9 V / 1.5 ohm\"."),
    ("(the) bode (plot) (of|for) (a|an) rc (low) (pass) (low-pass|high-pass) (high) (filter)", "Say how large they are, as in \"bode plot of 1/(0.001 s + 1)\", where 0.001 s is the resistance times the capacitance."),
    ("divide|division|dividing (a|by) (number) (by) zero|0 in *", "Quod does not run other languages, and they do not agree about this. In arithmetic a number divided by 0 has no value."),
    ("is * magnetic|ferromagnetic|a-magnet", "Quod has no table that says which materials are magnetic."),
    ("(how) (many) (db) (is) twice|half|double as loud", "How loud something seems is a matter of hearing, and no formula settles it. Of the sound itself this can be asked: \"add 60 dB and 60 dB\" or \"2x power in db\"."),
    ("how loud is|are (a|an|the) *", "Quod has no table of how loud things are."),
    ("how many * (are) (there) in (a|one) shot (glass)", "A shot is no fixed amount: it differs between countries and from bar to bar. With its size it can be converted, as in \"1.5 fl oz in ml\"."),
    ("# shot|shots (glass|glasses) (in|to) *", "A shot is no fixed amount: it differs between countries and from bar to bar. With its size it can be converted, as in \"1.5 fl oz in ml\"."),
    ("(find) (the|a) polynomial of|with degree # (passing) (going) through|for|to *", "A polynomial of degree 2 is settled by 3 points, one of degree 3 by 4 points, and so on. Through fewer points go many, and through more mostly none. The nearest one can be found: \"fit a polynomial of degree 2 to (0,0), (1,2), (2,8), (3,1)\"."),
    ("(does|do|will|can) (a|an|the) wood|brick|stone|rock|plastic|rubber|soap|oak|pine|glass (float|sink) (in|on) (water)", "That depends on the kind, and no density is known here for a material as general as this. With its density it can be told: \"does a 600 kg/m3 block float\"."),
    ("is # hot|cold|warm|cool|freezing", "Whether that is much is for you to say. The other scale can help: \"20 c in f\" or \"100 f in c\"."),
    ("(*) password (*)", "Quod cannot tell how good a password is that somebody chose. For one that was drawn at random it can: \"how safe is an 8 character random password with letters and digits\"."),
    ("(how) (long) (would|does|will) (it) (take) (to) get|fly|travel|go to mars|venus|mercury|jupiter|saturn|uranus|neptune (at|with|from) *", "How far a planet is from the Earth changes from day to day, and no rocket flies there in a straight line. \"how far is mars today\" can be answered."),
    ("(how) (hot) (is|temperature) (of) (the) (core|center|centre) of the sun|earth", "Quod knows the temperature at the surface only, as in \"temperature of the sun\"."),
    ("(how) (many) steps (are) (there) (in|per|to) (a|one) mile|kilometer|kilometre|km", "That depends on how long a step is. With its length it can be worked out: \"1 mile / 75 cm\"."),
    ("what time is it (now)", "Name a place, as in \"what time is it in london\"."),
];
/// Refusals that would speak of something else than what was asked, whatever reader they come from
const OFF: &[(&str, &str)] = &[
    ("how many calories should|does|do|can * (eat|need|have) (*)", "A mistake here could hurt somebody, so the energy that a body needs stays off until a doctor or a nurse has read it. The energy of a food can be asked: \"calories in 2 eggs\"."),
    ("(what) (is) (the) creatinine|kidney clearance|function *", "A mistake here could hurt somebody, so figures about the kidneys stay off until a doctor or a nurse has read them."),
    ("(what) (is) (the) manhattan|taxicab|taxi|city-block distance *", "The manhattan distance adds up the steps along the axes, and no streets of towns are known here. For two points it can be asked as a sum: \"abs(1-4) + abs(2-6)\"."),
    ("(what) (is) (the) escape velocity of|from (a) black hole", "For a black hole it is the speed of light at the horizon, whatever the mass. How large that is can be asked: \"schwarzschild radius of the sun\"."),
    ("(what) (is) (the) phase|gain margin of|for #", "A phase margin belongs to a transfer function, as in \"phase margin of 10/(s(s+1))\"."),
    ("pid (controller) (for|with) (a) # (%) (percent) overshoot", "A controller is tuned for something: add its transfer function, as in \"pid for 10% overshoot for 1/(s+1)^3\"."),
    ("(how) (many) units of alcohol (are) (in) *", "A mistake here could hurt somebody, so units of alcohol stay off until a doctor or a nurse has read them."),
    ("a|the ball bounces|bouncing from # (losing|loses) (*)", "The question is missing: ask how far the ball travels in total, as in \"a ball bounces from 2 m to 80 % of its height each time, how far does it travel in total\"."),
    ("simplify not|! *", "Quod has no shortest form for statements. It can say when they are true, as in \"truth table for not (a and not b)\", and whether two are the same: \"is (p -> q) equivalent to (not p or q)\"."),
];
/// These have an answer in one of the areas, but as if a word in them were not there
const NEVER: &[(&str, &str)] = &[
    ("how many months (of) (the|a) (year) have|has (at-least|only|exactly) # days", "All 12 months have at least 28 days, 11 have at least 30 and 7 have 31. How long 28 days are is another question: \"28 days in months\"."),
    ("is 1/0 stable", "A number divided by 0 has no value, so this is no transfer function. A question that works is \"is 1/(s^2+s+1) stable\"."),
    ("(is) the empty set a group (*)", "No. A group needs a neutral element, and the empty set has no element at all. The smallest group has one element."),
    ("(what) (is) (the) volume|surface|area of a|the mesh|model (*) (in) (a|an|my|the) stl|obj|off (file)", "The numbers of the mesh stand in the file. Open it first: drop it on the page, or write \"open the mesh in part.stl\"."),
    ("what is a good cpk (value)", "What is good is agreed between buyer and maker, and Quod has no list of it. The value itself can be worked out: \"cpk with mean 10, sd 0.1, limits 9.7 and 10.3\"."),
    ("(the) frequency|frequencies of * masses (and|with|on|joined-by) * springs", "The frequencies depend on the masses and on how stiff the springs are. For one of them it can be asked as \"frequency of a mass of 2 kg on a spring with 50 N/m\"."),
    ("(how) (long|what) (is) (the) length (of) (the|a) spiral r = *", "A spiral has no end, so its length depends on where it stops. From 0 to an angle a it is the integral of sqrt(r^2 + r'^2): \"integrate sqrt(t^2 + 1) from 0 to 2 pi\" for one turn of r = t."),
    ("(what|how) (much) (is|does|do|are) (the) (price|cost) (of) (a|an|one|1) kilo|kilogram|kg|ounce|oz|gram|g|bar (of) gold|silver|platinum|palladium (worth|cost) (now|today)", "Quod has no live prices, and those of metals change by the minute. How much substance it is can be asked, as in \"moles in 1 kg of gold\"."),
    ("forecast|predict (what|how) (is) (will) (the) (future) (price|value|rate|course) (of) gold|silver|oil|bitcoin|stocks|shares|dollar|euro (*)", "Quod makes no forecast of prices: it has no live data, and the prices of yesterday do not say those of tomorrow. How numbers of your own go on can be asked, as in \"forecast 40000, 42000, 45000\"."),
    ("(practice|practise) telling|reading (the) time|clock", "There are no exercises on the clock yet. A clock can be shown, as in \"half past four on a clock\"."),
    ("math|maths|mathematics (exercises|problems) for a|my 3|4|5|6 year old|olds", "The lists of what children learn begin at the age of 7. Pictures for younger ones can be asked, as in \"show 3 + 4 on a number line\"."),
    ("# (and|with|,) # led current", "An LED takes a part of the voltage itself, which its data sheet names, and only the rest lies across the resistor. With 2 V for the LED it can be asked as \"(5 V - 2 V) / 330 ohm\"."),
    ("(what) (is) (the) current through|of|in (a|an|the) led at|with|on # (and|with|,) (a) # (resistor)", "An LED takes a part of the voltage itself, which its data sheet names, and only the rest lies across the resistor. With 2 V for the LED it can be asked as \"(5 V - 2 V) / 330 ohm\"."),
];
pub fn never(t: &str) -> Option<&'static str> {
    // Whatever is asked about it, and C is no charge here
    let w: Vec<String> = t.to_lowercase().split(' ').map(str::to_string).collect();
    let cold = w.windows(2).any(|w| w[0].parse::<f64>().is_ok_and(|n| match w[1].trim_start_matches(['°', '-']).trim_end_matches(['?', ',', '.']) {
        "c" | "celsius" | "degc" => n < -273.15,
        "f" | "fahrenheit" | "degf" => n < -459.67,
        "k" | "kelvin" => n < 0.0,
        _ => false,
    }));
    if cold && !w.iter().any(|w| matches!(w.as_str(), "change" | "difference" | "colder" | "charge")) {
        return Some("Nothing is colder than absolute zero, which is 0 K, -273.15 °C or -459.67 °F.");
    }
    let t = t.trim().trim_end_matches(['?', '.', '!']);
    if t.len() > 200 { return None }
    // 3/4 as a bar is a picture, and 3 as a bar has no whole
    if t.strip_suffix(" as a bar").is_some_and(|n| !n.is_empty() && n.bytes().all(|c| c.is_ascii_digit())) {
        return Some("A bar shows a part of something: how much is the whole? \"3/4 as a bar\" can be asked.");
    }
    // A train does not walk, and nobody knows how fast it goes
    if fits(t, "how long does|will|would (it) (a|an|the|my) train|car|bus|plane|bike|truck|ship|boat take|need to go|travel|cover|do #").iter().any(|c| !c.is_empty() && !c[0].contains([',', '/']) && !c[0].contains(" at ")) {
        return Some(SPEED);
    }
    NEVER.iter().find(|(p, _)| !fits(t, p).is_empty()).map(|h| h.1)
}
pub fn off(t: &str) -> Option<&'static str> {
    let t = t.trim().trim_end_matches(['?', '.', '!']);
    // "photo.png"
    let file = !t.contains(' ') && t.rsplit_once('.').is_some_and(|(n, e)| !n.is_empty() && matches!(e, "png" | "jpg" | "jpeg" | "gif" | "pdf" | "docx" | "xlsx" | "csv" | "txt" | "zip" | "mp3" | "mp4"));
    if file { return Some("This is the name of a file, and Quod sees only what is typed or pasted here. A table can be pasted as text.") }
    // Does the last bracket stand above or below the line?
    if t.contains("stable") && t.split_once(")/(").and_then(|(_, r)| r.split_once(")(")).is_some_and(|(a, _)| !a.contains(')')) && !t.contains(")/((") {
        return Some("This can be read in two ways: is the last bracket below the line or above it? Write \"(s+1)/((s+1)*(s-2))\" or \"((s+1)/(s+1))*(s-2)\".");
    }
    OFF.iter().find(|(p, _)| !fits(t, p).is_empty()).map(|h| h.1)
}
pub fn hint(t: &str) -> Option<&'static str> {
    if fits(t, "(how) (much) (is) # off #").iter().any(|c| c.iter().all(|x| x.parse::<f64>().is_ok())) {
        return Some("This can mean a part or an amount. \"30% off 80\" takes 30 percent away, and \"80 - 30\" takes 30 away.");
    }
    if fits(t, "* in|over|among (the) real|reals (numbers)").iter().any(|c| c[0].to_lowercase().starts_with("sqrt(-")) {
        return Some("No real number has a square below 0, so there is no real square root of a number below 0. Without \"real\" the question gives the complex one, as in \"sqrt(-4)\".");
    }
    if t.split_once(':').is_some_and(|(a, b)| [a.trim(), b.trim()].iter().all(|x| !x.is_empty() && x.len() < 7 && x.bytes().all(|c| c.is_ascii_digit()))) { return Some(RATIO) }
    // "until a steel ball of 5 cm warms through" names no time of the day
    let clock = |c: &Vec<&str>| c.first().is_none_or(|x| x.starts_with(|c: char| c.is_ascii_digit()));
    // Water that is added to a solution of 30 % is not what a body needs
    let mixed = t.contains('%') || ["add", "added", "solution", "mix", "mixture", "dilute", "tank", "bucket"].iter().any(|w| t.split(|c: char| !c.is_alphabetic()).any(|x| x == *w));
    HINTS.iter().find(|(p, s)| !(mixed && *s == SLEEP) && fits(t, p).iter().any(|c| *s != NOW || clock(c))).map(|h| h.1)
}
fn filled(to: &str, c: &[&str]) -> String {
    c.iter().enumerate().fold(to.to_string(), |s, (k, x)| s.replace(&format!("${}", k + 1), x.trim_end_matches(['.', ',']))).replace("%%", "%")
}
/// For every wording that makes the question `made` from `t`: the words that it has no place for.
pub(crate) fn ways(t: &str, made: &str) -> Vec<Vec<String>> {
    let rows = SAID.iter().chain(MEANT).chain(CLAIMS).filter(|r| made.starts_with(r.1.split(['$', '%']).next().unwrap_or("")));
    rows.flat_map(|(p, to)| fits(t, p).into_iter().filter(|c| filled(to, c) == made).map(|c| unused(to, &c).into_iter().map(String::from).collect()).collect::<Vec<_>>()).collect()
}
/// What a pattern took from a sentence and has no place for in the question.
pub(crate) fn unused<'a>(to: &str, c: &[&'a str]) -> Vec<&'a str> {
    c.iter().enumerate().filter(|(k, x)| !x.is_empty() && !to.contains("$0") && !to.contains(&format!("${}", k + 1))).map(|x| *x.1).collect()
}
/// "the film casablanca" and "imagine song": the title and nothing asked about it.
fn work(t: &str) -> Option<String> {
    const SORTS: [&str; 12] = ["film", "movie", "book", "novel", "poem", "song", "album", "opera", "musical", "painting", "sculpture", "show"];
    let sort = |w: Option<&str>| w.is_some_and(|w| SORTS.contains(&w));
    let bare = t.strip_prefix("the ").unwrap_or(t);
    let first = bare.strip_prefix("tv ").unwrap_or(bare);
    if first.contains(' ') && sort(first.split(' ').next()) { return Some(format!("tell me about the {bare}")) }
    // "casablanca 1942"
    let year = |w: &str| w.len() == 4 && w.starts_with(['1', '2']) && w.bytes().all(|b| b.is_ascii_digit());
    if t.rsplit_once(' ').is_some_and(|(n, y)| year(y) && !n.contains(|c: char| c.is_ascii_digit()) && n.split(' ').count() < 7) { return Some(format!("works called {t}")) }
    (t.contains(' ') && sort(t.rsplit(' ').next())).then(|| format!("tell me about {t}"))
}
pub fn said(t: &str) -> Vec<String> {
    let mut out: Vec<String> = rows(t).or_else(|| points(t)).or_else(|| torque(t)).or_else(|| pitch(t)).or_else(|| bare_list(t)).or_else(|| map_area(t)).or_else(|| invoice(t)).or_else(|| work(t)).into_iter().collect();
    for (p, to) in SAID {
        // Of "2.5 kg flour" the measure is 2.5 kg and not 2.5, and of "50 euros plus 19" it is 50 euros and not 50
        let mut v = fits(t, p);
        v.sort_by_key(|c| c.windows(2).any(|w| w[0].parse::<f64>().is_ok() && w[1].split(' ').next().is_some_and(|u| quod_area::unit::unit(u).is_some())) || c.iter().any(|x| x.starts_with(char::is_alphabetic) && x.contains(' ') && x.contains(|d: char| d.is_ascii_digit())));
        for c in v.into_iter().take(3) {
            out.push(filled(to, &c));
        }
    }
    // "thanksgiving 2027"
    if let Some((day, _)) = t.rsplit_once(' ').filter(|(d, y)| y.len() == 4 && y.starts_with(['1', '2']) && y.bytes().all(|c| c.is_ascii_digit()) && d.split(' ').count() < 4 && !d.contains(|c: char| c.is_ascii_digit()) && !d.starts_with("when")) {
        out.push(format!("when is {day} {}", &t[day.len() + 1..]));
    }
    out.extend(grand(t));
    // "matrix multiply [[1,2],[3,4]] [[5,6],[7,8]]"
    if let Some((a, b)) = t.split_once("]] [[").or_else(|| t.split_once("]] and [[")).or_else(|| t.split_once("]] by [[")).filter(|_| t.contains("multipl")) {
        out.push(format!("{}]] * [[{b}", &a[a.find('[').unwrap_or(0)..]));
    }
    if t.contains("sin^2 + cos^2") {
        out.push(t.replace("sin^2 + cos^2", "sin(x)^2 + cos(x)^2"));
    }
    // A map scale such as 1:50 is no number
    out.extend(fits(t, "scale|multiply # by #").first().filter(|c| c.iter().all(|x| !x.contains(':'))).map(|c| format!("{} * {}", c[0], c[1])));
    out.extend(others(t).or_else(|| ages(t)).or_else(|| consecutive(t)).or_else(|| all_of(t)));
    out
}
/// "1 billion divided by 7": the number in digits.
fn grand(t: &str) -> Option<String> {
    let mut w: Vec<String> = t.split(' ').map(str::to_string).collect();
    let words = ["million", "billion", "trillion", "divided", "by", "times", "plus", "minus", "multiplied", "what", "is"];
    let zeros = |x: &str| match x { "million" => Some(1e6), "billion" => Some(1e9), "trillion" => Some(1e12), _ => None };
    if w.iter().any(|x| x.starts_with(char::is_alphabetic) && !words.contains(&x.as_str())) { return None }
    let mut any = false;
    for k in (1..w.len()).rev() {
        let (Some(z), Ok(n)) = (zeros(&w[k]), w[k - 1].parse::<f64>()) else { continue };
        // Whole and small enough to be exact in a float
        let whole = (n * z).round();
        if whole.abs() >= 9e15 || (n * z - whole).abs() > 1e-15 * z { return None }
        w[k - 1] = format!("{whole}");
        w.remove(k);
        any = true;
    }
    any.then(|| w.join(" "))
}
/// "determinant of 2 1 3; 0 4 1; 5 2 1": the rows of a matrix end with semicolons.
fn rows(t: &str) -> Option<String> {
    let at = t.find(|c: char| c.is_ascii_digit() || c == '-')?;
    let v: Vec<Vec<&str>> = t[at..].split(';').map(|r| r.split([' ', ',']).filter(|x| !x.is_empty()).collect()).collect();
    let even = v.len() > 1 && v[0].len() > 1 && v.iter().all(|r| r.len() == v[0].len() && r.iter().all(|x| x.parse::<f64>().is_ok()));
    even.then(|| format!("{}[{}]", &t[..at], v.iter().map(|r| format!("[{}]", r.join(","))).collect::<Vec<_>>().join(",")))
}
/// "invoice for 3 hours at 50 euros plus 19 % vat": what the hours cost is one amount, and the tax goes on top.
fn invoice(t: &str) -> Option<String> {
    let c = fits(t, "(my|an) invoice|bill (for|of|over) * hours at * (an|per) (hour) plus * vat|tax|gst").into_iter().next()?;
    let (rate, coin) = c[1].split_once(' ').unwrap_or((c[1], ""));
    let sum = c[0].parse::<f64>().ok()? * rate.parse::<f64>().ok()?;
    Some(format!("{} {coin} plus {} vat", (sum * 100.0).round() / 100.0, c[2].replace(" %", "%")).replace("  ", " "))
}
/// "a lake is 4 cm2 on a 1:50000 map, how big is it really": areas grow with the square of the scale.
fn map_area(t: &str) -> Option<String> {
    let c = fits(t, "(a|the|my) lake|field|forest|area|island|park (is|has|measures) # on a|the # map (,) how big|large (is) (it) (that) (really) (in) (reality)").into_iter().next()?;
    let (n, area) = (c[1].strip_prefix("1:")?.parse::<u32>().ok()?, c[0].replace("m2", "m^2"));
    area.ends_with("m^2").then(|| format!("{area} * {n}^2 in km^2"))
}
/// "lowest common multiple of 6 8 and 15": numbers with nothing between them.
fn bare_list(t: &str) -> Option<String> {
    let w: Vec<&str> = t.split(' ').collect();
    let number = |k: usize| w.get(k).is_some_and(|x| x.parse::<f64>().is_ok());
    let lists = ["multiple", "lcm", "gcd", "divisor", "factor", "mean", "average", "median", "mode", "sum", "largest", "smallest", "range", "sort"].iter().any(|k| w.contains(k));
    (lists && !t.contains(',') && w.iter().any(|x| *x == "and")).then(|| w.iter().enumerate().map(|(k, x)| if number(k) && number(k + 1) { format!("{x},") } else { x.to_string() }).collect::<Vec<_>>().join(" ")).filter(|s| s.contains(','))
}
/// "parabola through (0,0) (1,1) (2,4)": points without commas between them.
fn points(t: &str) -> Option<String> {
    if t.starts_with("distance (") && t.matches(") (").count() == 1 {
        return Some(t.replace(") (", ") and (").replace("distance (", "distance between ("));
    }
    (t.contains(") (") && ["parabola", "line", "circle", "triangle", "polygon", "distance", "slope", "plane", "midpoint"].iter().any(|w| t.contains(w))).then(|| {
        let joined = t.replace(") (", "),(");
        if joined.starts_with("parabola") { format!("equation of {joined}") } else { joined }
    })
}
/// "E=mc2 for 1 gram"
fn einstein(low: &str) -> Option<String> {
    let rest = ["e=mc2", "e=mc^2", "e=mc²", "e = mc2", "e = mc^2", "e = mc²"].iter().find_map(|p| low.strip_prefix(p))?.trim_start_matches([' ', ',']);
    let rest = ["for ", "with ", "if ", "when ", "where ", "of "].iter().find_map(|p| rest.strip_prefix(p)).unwrap_or(rest);
    let mass = rest.trim_start_matches("m = ").trim_start_matches("m=");
    let known = quod_area::unit::read(mass).is_some() && mass.contains(char::is_alphabetic);
    known.then(|| format!("mass energy of {mass}"))
}
/// "2d6" is how players write two dice, and nobody writes 12*d so.
fn dice(low: &str) -> Option<String> {
    let (n, sides) = low.split_once('d')?;
    let few = n.parse::<u32>().is_ok_and(|n| (1..=20).contains(&n));
    (few && matches!(sides, "4" | "6" | "8" | "10" | "12" | "20")).then(|| format!("{low} mean"))
}
/// "size of mars"
fn planet(low: &str) -> Option<String> {
    let p = low.trim_start_matches("the ").trim_start_matches("size of ").trim_start_matches("the ");
    let known = ["mercury", "venus", "earth", "mars", "jupiter", "saturn", "uranus", "neptune", "moon", "sun"].contains(&p);
    (low.contains("size of ") && known).then(|| format!("diameter of {p}"))
}
/// "a +2 diopter lens": the sign says only that it is no minus.
fn signed(t: &str) -> Option<String> {
    let mut w: Vec<&str> = t.split(' ').collect();
    let k = (1..w.len()).find(|k| matches!(w[k - 1], "a" | "of" | "with") && w[*k].strip_prefix('+').is_some_and(|n| n.parse::<f64>().is_ok()))?;
    w[k] = &w[k][1..];
    Some(w.join(" "))
}
/// "Q3 graph" and "K5 graph" name a graph, and no function Q3.
fn known_graph(t: &str) -> Option<String> {
    let g = t.strip_suffix(" graph")?;
    (g.starts_with(['K', 'Q', 'C', 'P', 'W']) && g.len() > 1 && g[1..].chars().all(|c| c.is_ascii_digit())).then(|| format!("draw the graph {g}"))
}
/// "torque 200nm at 3000 rpm power": next to a torque nm are newton metres and no nanometres.
fn torque(t: &str) -> Option<String> {
    let c = fits(t, "(what) (is) (the) (power) (of|with|at) torque (of|is) # (nm) (and|at) # rpm (,) (what|how) (much) (is) (the) (power)").into_iter().find(|c| c[1].parse::<f64>().is_ok())?;
    let n = c[0].to_lowercase();
    let n = n.trim_end_matches("nm").trim();
    (t.contains("power") && n.parse::<f64>().is_ok()).then(|| format!("power of {n} N*m at {} rpm", c[1]))
}
/// "note a4 frequency", "frequency of middle c": equal steps from the A of 440 Hz.
fn pitch(t: &str) -> Option<String> {
    let low = t.to_lowercase().replace("middle c", "c4");
    let c = ["(what) (is) (the) frequency (of) (the) (note) *", "(the) (note) * frequency", "how many hz|hertz is (the) (note) *"].iter().find_map(|p| fits(&low, p).first().map(|c| c[0].to_string()))?;
    let v: Vec<char> = c.chars().collect();
    let (letter, sharp, octave) = match v[..] { [l, o] => (l, 0, o), [l, '#', o] => (l, 1, o), [l, 'b', o] => (l, -1, o), _ => return None };
    let step = [('c', -9), ('d', -7), ('e', -5), ('f', -4), ('g', -2), ('a', 0), ('b', 2)].iter().find(|x| x.0 == letter)?.1 + sharp;
    let n = step + 12 * (octave.to_digit(10)? as i32 - 4);
    Some(if n == 0 { "440 Hz".into() } else { format!("440 * 2^({n}/12)") })
}
/// "24 kids in class and 3/8 are boys how many girls"
fn others(t: &str) -> Option<String> {
    let c = fits(t, "(there) (is|are|were) # kids|children|students|pupils|people|members|guests (in) (a|the|my) (class|group|team|club|school|room) (,) (and) # (of) (them) are|were * (,) how many (are) * (are) (there)").into_iter().find(|c| c[0].parse::<u32>().is_ok())?;
    let part = if let Some(p) = c[1].strip_suffix('%') { format!("({p}/100)") } else if c[1].contains('/') { format!("({})", c[1]) } else { return None };
    let (is, asked) = (c[2].to_lowercase(), c[3].to_lowercase());
    if is == asked {
        return Some(format!("{} * {part}", c[0]));
    }
    PAIRS.iter().any(|(a, b)| (is == *a && asked == *b) || (is == *b && asked == *a)).then(|| format!("{} * (1 - {part})", c[0]))
}
/// "tom is twice as old as anna, together they are 36": an equation in the first letters of the names.
fn ages(t: &str) -> Option<String> {
    let c = fits(t, "* is|are twice|three-times|four-times|double as old as * (,) (and) together (they) (are) # (years) (,) how old (are|is) *").into_iter().next()?;
    let times = if t.contains("three times") { 3 } else if t.contains("four times") { 4 } else { 2 };
    let letter = |n: &str| n.chars().next().filter(|a| a.is_ascii_alphabetic() && !n.contains(' ')).map(|a| a.to_ascii_lowercase()).filter(|a| !matches!(a, 'e' | 'i'));
    let (a, b) = (letter(c[0])?, letter(c[1])?);
    (a != b).then(|| format!("solve {a} = {times}{b}, {a} + {b} = {}", c[2]))
}
/// "three consecutive numbers add up to 72"
fn consecutive(t: &str) -> Option<String> {
    let c = fits(t, "(the) (sum) (of) two|three|four|five|2|3|4|5 consecutive (even|odd) (whole) numbers|integers (that|which) (have) (a|the) (is|are) (add) (up) (sum) (to|of) # (,) (what|find|which) (are) (they|them|the) (numbers)").into_iter().next()?;
    let n = [("two", '2'), ("three", '3'), ("four", '4'), ("five", '5')].iter().position(|(w, d)| t.to_lowercase().split(' ').take(4).any(|x| x == *w || x == d.to_string()))? + 2;
    let step = 1 + (t.contains(" even ") || t.contains(" odd ")) as usize;
    let sum: Vec<String> = (0..n).map(|k| if k == 0 { "n".into() } else { format!("(n + {})", k * step) }).collect();
    c[0].parse::<u32>().is_ok().then(|| format!("solve {} = {}", sum.join(" + "), c[0]))
}
/// "smallest number divisible by 1 to 10"
fn all_of(t: &str) -> Option<String> {
    let c = fits(t, "(what) (is) (the) smallest|lowest|least (positive) (whole) number|integer (that) (is) (can) (be) (evenly) divisible|divided|dividable by (all) (of) (the) (numbers) (from) 1 to|through #").into_iter().next()?;
    let n = c[0].parse::<usize>().ok().filter(|n| (2..41).contains(n))?;
    Some(format!("lcm of {}", (1..=n).map(|k| k.to_string()).collect::<Vec<_>>().join(", ")))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn sentences_become_plain_questions() {
        for (a, b) in [
            ("i have 2.5 kg flour, each bread takes 450g, how many breads can i make", "2.5 kg / 450g"), ("one pipe fills a tank in 3 hours another in 6 how long together", "1/(1/3 + 1/6)"), ("determinant of 2 1 3; 0 4 1; 5 2 1", "determinant of [[2,1,3],[0,4,1],[5,2,1]]"),
            ("if something costs 90 after a 10% discount what was it before", "what was the price before a 10% discount if it is now 90"), ("if a coat costs 90 after a 10% discount what was it before", "what was the price before a 10% discount if it is now 90"),
            ("the film casablanca", "tell me about the film casablanca"), ("casablanca 1942", "works called casablanca 1942"), ("note a4 frequency", "440 Hz"), ("frequency of middle c", "440 * 2^(-9/12)"), ("torque 200nm at 3000 rpm power", "power of 200 N*m at 3000 rpm"), ("smallest number divisible by 1 to 10", "lcm of 1, 2, 3, 4, 5, 6, 7, 8, 9, 10"),
            ("a pack of 6 costs 4.50, how much is one", "4.50 / 6"), ("4 kids share 30 sweets equally how many are left over", "30 mod 4"), ("3 lb chicken at 20 min per pound plus 20 min", "3 lb * 20 min / (1 pound) + 20 min"), ("how much salt for 2% brine with 1.5 litres water", "2% of 1.5 litres * 1 kg/l"), ("what is a 2% slope over 7 m", "2% of 7 m"), ("5/8 - 3/16 in inches", "5/8 inch - 3/16 inch"), ("price without 19% VAT if gross is 119", "net price from 119 gross with 19% vat"), ("how much of 80 mg is left after 3 half lives", "80 mg / 2^3"), ("how many bits for 1000 values", "BitsNeeded[1000 - 1]"), ("my son was born on 14 February 2015 how old is he on 1 September 2026", "how old is somebody born on 14 February 2015 on 1 September 2026"),
            ("invoice for 3 hours at 50 euros plus 19 % vat", "150 euros plus 19% vat"), ("the medians of a triangle meet in one point", "do the medians of a triangle meet in one point"), ("decibel sum 60 and 63", "add 60 dB and 63 dB"), ("a lake is 4 cm2 on a 1:50000 map, how big is it really", "4 cm^2 * 50000^2 in km^2"), ("lowest common multiple of 6 8 and 15", "lowest common multiple of 6, 8 and 15"), ("i start at 8:30 and finish at 16:45 with 30 min break, how many hours did i work", "8:30 to 16:45 with a 30 min break"),
        ] {
            assert_eq!(said(a).first().map(String::as_str), Some(b), "{a}: {:?}", said(a));
        }
        for (a, b) in [("take 15 away from 40", "40 - 15"), ("what number times 7 is 84", "x * 7 = 84"), ("what plus 15 equals 42", "x + 15 = 42"), ("1 billion divided by 7", "1000000000 divided by 7"), ("1.1 million plus 5", "1100000 plus 5"),
            ("a car uses 8 l per 100 km how much for 350 km", "8 l * (350 km) / (100 km)"), ("2's complement of 5 in 8 bits", "5 in two's complement 8 bits"), ("how many liters in a 10 gallon tank", "10 gallon in liters")] {
            assert!(said(a).iter().any(|x| x == b), "{a}: {:?}", said(a));
        }
        assert_eq!(grand("2 million people in france"), None);
        for a in ["determinant of 2 1 3; 0 4", "note a9b frequency", "torque 200nm at 3000 rpm"] {
            assert!(said(a).is_empty(), "{a}: {:?}", said(a));
        }
        // Five feet are no 5 N*m
        assert_eq!(torque("torque 5 foot at 3000 rpm power"), None);
    }
    /// A template that names a piece which its pattern has not would leave "$3" in the question, an amount of money.
    #[test]
    fn every_piece_is_there() {
        for (p, to) in SAID.iter().chain(MEANT) {
            let pieces = p.split(' ').filter(|w| w.contains(['*', '#'])).count();
            assert!((pieces + 1..10).all(|k| !to.contains(&format!("${k}"))), "{p}: {to}");
        }
    }
    #[test]
    fn what_would_be_read_wrongly() {
        for (a, b) in [("two thirds of 90 plus 6", "(2/3)*90 plus 6"), ("solve 3x = 4 mod 7", "3x = 4 mod 7"), ("Solve the system x + y = 3, x - y = 1 mod 5", "solve x + y = 3, x - y = 1 mod 5"), ("solve x = 2 mod 3, x = 3 mod 5", "x = 2 mod 3, x = 3 mod 5"), ("32 mpg in litres per 100 km (US gallons)", "32 mpg us in litres per 100 km"), ("what speed do I need for a marathon in 3:30", "pace for a marathon in 3:30"), ("sqrt(-4) on the other branch", "-(sqrt(-4))"), ("is 5 a quadratic residue mod 11", "solve x^2 = 5 mod 11"), ("1/3 of 90 minus 5", "(1/3)*90 minus 5"), ("binary of the letter A", "\"A\" in binary"), ("how many tablespoons in a quarter cup", "how many tablespoons in 1/4 cup"), ("three quarter cup sugar", "3/4 cup sugar"), ("double the recipe 2/3 cup", "2/3 cup * 2"), ("angle of a slope 1 in 12", "arctan(1/(12)) in degrees"), ("anova for 3 4 5, 6 7 8", "anova {3,4,5}, {6,7,8}"), ("regression y on x: x 1 2 3 y 2 4 5", "linear regression x: 1, 2, 3, y: 2, 4, 5"), ("the angles of a triangle are x, 2x and 3x, find x", "solve x + 2x + 3x = 180"), ("power of a wind turbine 40 m rotor radius at 10 m/s", "wind turbine power 80 m diameter 10 m/s"), ("linreg 1,2 2,4 3,7", "fit a line to the points (1,2), (2,4), (3,7)"), ("95% confidence interval mean 50 sd 10 n 100 (z)", "95% confidence interval for mean 50 with population standard deviation 10 and n = 100"), ("gcd of x^4-1 and x^6-1", "PolynomialGCD[x^4 - 1, x^6 - 1]"), ("all real solutions of x^3 - 2x - 5 = 0", "Solve[x^3 - 2*x - 5 == 0, x, Reals]"), ("A1:A3 = 1, 2, 3; =SUM(A1:A3)*2", "=SUM(A1:A3)*2 for A1:A3 = 1, 2, 3"), ("price per barrel of oil", "price per 1 bbl"), ("600 g pasta for 4 people how much for 7", "600 g * 7 / 4"), ("is (3,4,5) a right triangle", "is a triangle with sides 3,4,5 right"), ("what does morse ... --- ... mean", "what does \"... --- ...\" mean in morse code"), ("3 dozen eggs", "3 * 12"), ("is 5 more than 3", "is 5 greater than 3"), ("is 0.5 less than 0.4", "is 0.4 greater than 0.5"), ("price before vat of 119 at 19%", "119 including 19% tax"), ("how many ounces in a gallon", "1 gallon in fl oz"), ("12 oz in ml", "12 fl oz in ml"), ("a million minus one", "one million minus one"), ("hectares in 2 km^2", "2 km^2 in hectares"), ("teaspoons in 3 tablespoons", "3 tablespoons in teaspoons"), ("ounces in a pint", "1 pint in fl oz"), ("grams in 2 kg", "2 kg in grams"), ("5 people share 3 pizzas how much each", "3 / 5"), ("raise from 2400 to 2550 percent", "percent change from 2400 to 2550"), ("grams of butter in a stick", "1 stick butter in grams"), ("28 mpg in l per 100 km", "28 mpg in l/100km"), ("E=mc2 for 1 gram", "mass energy of 1 gram"), ("2d6", "2d6 mean"), ("Q3 graph", "draw the graph Q3"), ("size of the moon", "diameter of moon"), ("focal length of a +2 diopter lens", "focal length of a 2 diopter lens"), ("planets in order", "the 8 closest planets to the sun"), ("how much does 1000 litres of water weigh", "1000 litres * 1 kg/l in kg"), ("how many cards in a deck are red", "52/2")] {
            assert_eq!(meant(a).map(|s| s.text).as_deref(), Some(b), "{a}");
        }
        for (a, b) in [("average of 4 8 times 3", "(4 + 8)/2 * 3"), ("{1,2,3} sum times 2", "(1 + 2 + 3) * 2"), ("days from may 3 to 7 2027", "days from may 3 2027 to may 7 2027"), ("working days between 3 and 7 may 2027", "working days between 3 may 2027 and 7 may 2027"),
            ("3 dozen plus 5", "3 * 12 plus 5"), ("10k in miles", "10 km in miles"), ("pascals triangle 6 rows", "Table[Binomial[n, k], {n, 0, 6 - 1}, {k, 0, n}]")] {
            assert_eq!(meant(a).map(|s| s.text).as_deref(), Some(b), "{a}");
        }
        assert_eq!(whole_list("sum of 5 and 3 times 2"), None);
        assert_eq!(claim("two odd numbers have an even sum?").map(|s| s.text).as_deref(), Some("the sum of two odd numbers is even"));
        assert_eq!(claim("two odd numbers have an equal sum"), None);
        for a in ["1/3 of 90", "third of may 2026", "a third side of 5", "x of 5 minus 2", "how many ounces in a pound", "raise from 19 to 21 percent", "people in france", "hectares in a square km", "12 oz in g", "5 more than 3", "119 plus 19% tax", "a quarter of the cup", "double the recipe: 300 g flour, 2 eggs", "is (0,0),(1,0),(0,1) a right triangle", "2d", "gcd of 12 and 18", "regression of price on size", "e=mc2", "|x| < 3", "letter to my landlord"] {
            assert_eq!(meant(a), None, "{a}");
        }
        for (a, b) in [("fft of [1,2]", Some("fft of {1,2}")), ("f [[1,2],[3,1]]", Some("f {{1,2},{3,1}}")), ("Sin[1]", None), ("plot [x, 2]", None), ("[1,2]", None)] {
            assert_eq!(braces(a).as_deref(), b, "{a}");
        }
        assert!(off("photo.png").is_some() && off("is (s+1)/(s+1)(s-2) stable").is_some() && off("is (s+1)/((s+1)(s-2)) stable").is_none() && off("phase margin of 1/(s+1)").is_none_or(|m| !m.contains("missing")));
        assert!(hint("bmi calculator").is_some() && hint("bmi 80 kg 1.80 m").is_none());
    }
}
