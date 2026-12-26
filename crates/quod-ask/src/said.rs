//! Whole sentences as people type them, each turned into the plain wording that a reader knows. A star takes any words, a # takes a
//! number or a measure. What was read stands under the question, so nobody has to guess what was made of a sentence.
use crate::words::fits;

const SAID: &[(&str, &str)] = &[
    // ---------- kitchen ----------
    ("(if|when) (i) (need|have|want) # (of) (sugar|flour|butter|milk|water|rice|oil) but|and (i|am) (am) doubling|double|doubled (the|my) (recipe) (,) how (much) (is) (do) (it|that|i) (need)", "$1 * 2"),
    ("double|twice #", "$1 * 2"),
    ("triple|thrice #", "$1 * 3"),
    ("# doubled", "$1 * 2"),
    ("# tripled", "$1 * 3"),
    ("# halved", "$1 / 2"),
    ("halve #", "$1 / 2"),
    ("(i) (we) bought|buy|ordered|order|got|have # * at|for # each|apiece (,) how much (is|does|do|will|did) (that|it|i|we) (cost|pay|spend) (in) (total|all|altogether)", "$1 * $3"),
    ("(i) (we) earn|make|get # (a|per) (month|year|week) (and) (but) pay|lose # (tax|taxes|in) (tax|taxes) (,) (what|how) (much) (is|do) (i|we) (left|keep|have|remains) (left|over)", "$1 minus $2"),
    ("(if) (something|it|a|an|the) (*) costs|cost # after (a|an) # discount|off|reduction|sale (,) what|how (much) (was|did) (it|the) (original|old) (price) (cost) (before) (originally)", "what was the price before a $3 discount if it is now $2"),
    ("how many * (are) (in) (a) dozen", "12"),
    ("(what) (is) (how) (much|many) (is) (a) dozen", "12"),
    ("how big|large|much is (a|an|one) hectare", "1 hectare in m^2"),
    ("how big|large|much is (a|an|one) acre", "1 acre in m^2"),
    ("(how) (much|many) (litres|liters) (of) water (is|are|fits) (in) (a) # (by|x) # (swimming) pool (that|which) (is) # deep", "volume of a box $1 by $2 by $3 in L"),
    ("(how) (much|many) (litres|liters) (of) water (is|are|fits) (in) (a) (swimming) pool (that|which) (is) (of) # by|x # (by|x|and) # (deep)", "volume of a box $1 by $2 by $3 in L"),
    ("add # and|to|plus #", "$1 + $2"),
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
    ("(i) (have) # shirts|tops|t-shirts (and|,) # pants|trousers|skirts|jeans (and|,) # (pairs) (of) shoes|hats|ties|jackets how many (different) (outfits|combinations|ways) (can) (i) (make|wear)", "$1 * $2 * $3"),
    ("(i) (have) # shirts|tops|t-shirts (and|,) # pants|trousers|skirts|jeans|hats|ties how many (different) (outfits|combinations|ways) (can) (i) (make|wear)", "$1 * $2"),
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
    ("bpm # (,) how long is (a|one) (quarter) (note|beat)", "60 s / $1"),
    ("# bpm (,) how long is (a|one) (quarter) (note|beat)", "60 s / $1"),
    ("how far does|will|would (a|the|my) car (travel|go|need) (when|while) (braking|brake|stopping|stop) from # at|with #", "($1)^2 / (2 * $2) in m"),
    ("spring constant if|when|of (a) (spring) # stretches (it|a) (spring) (by) #", "$1 * 9.80665 m/s^2 / ($2) in N/m"),
    ("pipe (inner|inside) (diameter) # (and|with) (speed|velocity) # (,) flow (rate)", "pi/4 * ($1)^2 * $2 in L/min"),
    ("aperture (diameter) (of) (a) # (lens) (at) f/#", "$1 / $2"),
    ("probability|chance (of) * is # (each|every|a|per) day (,) what about|probability|chance|is (the) (probability|chance) (of) no * for|in|on # days", "(1 - $2)^$4"),
    ("how many earths (can) (would) fit in|into|inside the sun", "volume of the sun / volume of the earth"),
    ("why (can|can't|cant|cannot) (not) (you|we|i|one) (not) (can't|cant|cannot) divide (a) (number) by zero|0", "1/0"),
    ("(how) (big) (is) (a) # (file) (download) at|with|on # (connection|internet) (,) how long", "download $1 at $2"),
    ("gear ratio (of) # (teeth) (to|and|:) # (teeth)", "$1 / $2"),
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
    ("convert # to|in * for the|my|an|a oven|recipe|cake", "$1 in $2"),
    ("how many * make|makes (up) #", "$2 in $1"),
    ("(my|the|a) recipe (is) (for|serves) # (people|persons) (,) but|and i cook|bake|make|need (it) for # (people|persons) (,) (it) (the) (recipe) (says|needs|uses|takes|has) *", "scale recipe for $1 people to $2 people: $3"),
    ("how many|much * (of) paint (do) (i) (need) for # if one|1|a litre|liter (does|covers|is) (enough) (for) #", "$2 / ($3 m^2/L) in L"),
    ("(what) (is) (the) circumference of a (bike|bicycle|car) wheel (with|of) (diameter) # in *", "circumference of circle with diameter $1 in $2"),
    ("(what) (is) (the) (find) missing side (of) (a) right triangle (with) hyp|hypotenuse # (and) (one) (side|leg) #", "right triangle hypotenuse $1 leg $2"),
    ("(what) (is) (the) (third) angle (of|in) (a) triangle if|when|with (the) (other) two (others) (are|angles) (are) # and #", "180 - $1 - $2"),
    ("is a triangle with sides # possible", "is there a triangle with sides $1"),
    ("(the) slope of (the|a) line through|between # and #", "slope of the line through ($1) and ($2)"),
    ("limit (of) * when|if|as|for * goes|tends|approaches (to) *", "limit of $1 as $2 goes to $3"),
    ("choose|pick|select # (people|persons|things|items|cards|books) (out) of|from #", "$2 choose $1"),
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
const MEANT: &[(&str, &str)] = &[
    ("is|was a|the|my|this coin fair if (it) (lands|shows|comes) (up) (on) heads|tails # times (out) of|in # (tosses|flips|throws|times)", "is my coin fair $1 heads in $2"),
    ("(the) mass|weight of # (of) water", "$1 * 1 kg/l in kg"),
    ("(how) (many) (is|are) (in) # dozen (eggs|donuts|doughnuts|roses|cookies|bagels|rolls|bottles|people|pencils|apples|oranges)", "$1 * 12"),
    ("scale|convert|adapt|change (a|the|my) recipe for # (people|persons|servings) with|of|that (has|uses|needs|takes) * to|for # (people|persons|servings)", "scale recipe for $1 people to $3 people: $2"),
    ("what does unicode (character) # mean", "unicode $1"),
    // "5 more than 3" is 8, but "is 5 more than 3" asks which is larger
    ("is # more|greater than #", "is $1 greater than $2"),
    ("is # less than #", "is $2 greater than $1"),
    ("(what) (is) (the) price|amount|cost|total before|without|excluding tax|vat|gst (of|if|for) (it) (is) # with|at|including|includes # (tax|vat|gst) (included)", "$1 including $2 tax"),
    ("how many words (are) (there) (in) (the|this) sentence|text|phrase (:) *", "how many words in \"$1\""),
    ("(run|running|finish) (a|the) marathon in # (hours|h)", "pace for a marathon in $1"),
    ("(what) (are) (the) (list) (name) (all) (the) (8|eight) planets (in) (the) (right|correct) order (from|by|of) (distance) (from|to) (the) (sun)", "the 8 closest planets to the sun"),
    ("(what) (are) (the) planets (ordered|sorted) by distance (from|to) (the) (sun)", "the 8 closest planets to the sun"),
    ("(what) (is) (the) order of (the) (8|eight) planets (from) (the) (sun)", "the 8 closest planets to the sun"),
    ("(what) percentile (is) (a) z|z-score (score) (of) (=) #", "percentile of z = $1"),
    ("how far (away) is the sun (away) (from) (the) (earth|us|here)", "distance from the earth to the sun"),
    ("(length) of a # (long) ship|rocket|rod|train at # c", "length contraction of $1 at $2 c"),
    ("# mpg to|in l|litres|liters per 100 km|kilometres|kilometers", "$1 mpg in l/100km"),
    ("how much does|do # of water weigh", "$1 * 1 kg/l in kg"),
    ("how many cards (in) (a) (deck) (of) (cards) (are) (in) (a) (deck) (are) red|black", "52/2"),
    ("how many cards (in) (a) (deck) (of) (cards) (are) (in) (a) (deck) (are) hearts|spades|clubs|diamonds", "52/4"),
    ("mpg to|in l/100km|l/100 (km) #", "$1 mpg in l/100km"),
    ("l/100km|l/100 (km) to|in mpg #", "$1 l/100km in mpg"),
    ("(recipe) (is) (for) # people|persons (uses|needs|takes|has|with|and) # (,) (and) (but) i cook|bake|make (it) (for) #", "scale recipe for $1 people to $3 people: $2"),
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
    let c = fits(low, "double|triple|halve|half|doubling|halving|tripling (a|the|my) recipe (of|with|for|:) #").into_iter().next()?;
    let v: Vec<&str> = c[0].split(' ').collect();
    let measure = v.len() < 4 && v[..v.len() - 1].iter().all(|x| x.starts_with(|c: char| c.is_ascii_digit())) && quod_area::unit::unit(v[v.len() - 1]).is_some();
    measure.then(|| format!("{} {}", c[0], if low.starts_with('d') { "* 2" } else if low.starts_with('t') { "* 3" } else { "/ 2" }))
}
/// "fft of [1,2,3]": a list in square brackets behind a word, as other programs write it. The areas write {1, 2, 3}.
pub fn braces(t: &str) -> Option<String> {
    let mut depth = 0;
    let (mut outside, mut inside) = (false, false);
    for c in t.chars() {
        match c {
            '[' => depth += 1,
            ']' => depth -= 1,
            _ if depth == 0 => outside |= c.is_alphabetic(),
            // No code: Sin[x] stays as it is
            _ if c.is_alphabetic() => return None,
            _ => inside |= c.is_ascii_digit(),
        }
    }
    (outside && inside && depth == 0 && t.contains(" [")).then(|| t.replace('[', "{").replace(']', "}"))
}
pub fn meant(t: &str) -> Option<String> {
    let (low, w) = (t.to_lowercase(), t.split(' ').collect::<Vec<_>>());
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
    if let Some(c) = fits(t, "(find|solve) (x) (where|for|if|when) # = # mod|modulo #").first().filter(|c| c[0].contains(char::is_alphabetic) && low.starts_with(['f', 's'])) {
        return Some(format!("{} = {} mod {}", c[0], c[1], c[2]));
    }
    if let Some(c) = fits(t, "* expand|expanded").first().filter(|c| c[0].contains(['(', '^'])) {
        return Some(format!("expand {}", c[0]));
    }
    MEANT.iter().find_map(|(p, to)| fits(t, p).first().map(|c| filled(to, c)))
}
const GRAVEL: &str = "The weight depends on the material and how wet it is. Quod can give the volume, as in \"volume of a box 20 m by 3 m by 10 cm\"; the seller says how much a cubic metre weighs.";
/// Questions that no wording can answer, with the reason and what can be asked in their place.
const HINTS: &[(&str, &str)] = &[
    ("* calculator|solver", "This is a calculator already: type the whole question with its numbers, such as \"bmi 80 kg 1.80 m\" or \"loan 10000 at 5% for 3 years\"."),
    ("how long (does|do|should|must) (it|i|you|we) (take) (to) boil|cook|bake|steam|fry|roast (a|an|the|my) (hard|soft|boiled|fresh) egg|eggs|pasta|spaghetti|rice|potatoes|potato|bread|pizza|cake (for|in|at) (*)", "Quod has no table of cooking times. The package or the recipe says how long."),
    ("(what) (is) (the) chance|probability of rain|snow (today|tomorrow|tonight|now)", "Quod has no live data and so no weather of today."),
    ("(what) (is) (a) (the) normal|good|healthy blood pressure", "A mistake here could hurt somebody, so the classes of blood pressure stay off until a doctor or a nurse has read them."),
    ("how many calories should|do|must i|you|we (need|eat|to) (to) (eat|a|per|each|every|day|daily|lose|weight) (*)", "A mistake here could hurt somebody, so the energy that a body needs stays off until a doctor or a nurse has read it. The energy of a food can be asked: \"calories in 2 eggs\"."),
    ("calorie|calories needs|need|requirement|requirements (of|for|per) *", "A mistake here could hurt somebody, so the energy that a body needs stays off until a doctor or a nurse has read it. The energy of a food can be asked: \"calories in 2 eggs\"."),
    ("(how) (long) (is) (a|the) flight time|duration|length (from|between) *", "Quod has no timetables of flights. It knows how far places are apart, as in \"distance from london to new york\"."),
    ("(the) weather|forecast (in|for|at) (*)", "Quod has no live data and so no weather of today. It knows the usual climate: \"average temperature in rome in july\"."),
    ("* (stock|share) price (today|now)", "Quod has no live data and so no prices of shares."),
    ("(my) dog|cat (is) # how old (is) (he|she|it|that) (in) (human) (years)", "There is no rule that turns the age of a dog or a cat into human years: it depends on the size and the breed. \"How long does a dog live\" can be answered."),
    ("gravel|sand|soil|mulch|topsoil * tons|tonnes|kg", GRAVEL),
    ("* gravel|sand|soil|mulch|topsoil * tons|tonnes|kg", GRAVEL),
    ("(how) (to) cook|roast|bake (a) # turkey|chicken|beef|roast|pork|ham (how) (long)", "Quod has no table of cooking times, because undercooked meat is a danger. Go by a meat thermometer and the label on the package."),
    ("rafter *", "Quod has no wording for rafters, but it is a right triangle: \"right triangle with legs 10 and 5\" gives the length for a run of 10 and a rise of 5."),
];
pub fn hint(t: &str) -> Option<&'static str> {
    // No table reaches below absolute zero, and the reason is worth more than "not understood"
    let w: Vec<String> = t.to_lowercase().split(' ').map(str::to_string).collect();
    let cold = w.windows(2).any(|w| w[0].parse::<f64>().is_ok_and(|n| match w[1].trim_start_matches(['°', '-']) {
        "c" | "celsius" | "degc" => n < -273.15,
        "f" | "fahrenheit" | "degf" => n < -459.67,
        "k" | "kelvin" => n < 0.0,
        _ => false,
    }));
    if cold {
        return Some("Nothing is colder than absolute zero, which is 0 K, -273.15 °C or -459.67 °F.");
    }
    if fits(t, "(how) (much) (is) # off #").iter().any(|c| c.iter().all(|x| x.parse::<f64>().is_ok())) {
        return Some("This can mean a part or an amount. \"30% off 80\" takes 30 percent away, and \"80 - 30\" takes 30 away.");
    }
    HINTS.iter().find(|(p, _)| !fits(t, p).is_empty()).map(|h| h.1)
}
fn filled(to: &str, c: &[&str]) -> String {
    c.iter().enumerate().fold(to.to_string(), |s, (k, x)| s.replace(&format!("${}", k + 1), x.trim_end_matches(['.', ',']))).replace("%%", "%")
}
pub fn said(t: &str) -> Vec<String> {
    let mut out: Vec<String> = rows(t).or_else(|| points(t)).or_else(|| torque(t)).or_else(|| pitch(t)).or_else(|| bare_list(t)).or_else(|| map_area(t)).or_else(|| invoice(t)).into_iter().collect();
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
    if t.contains("sin^2 + cos^2") {
        out.push(t.replace("sin^2 + cos^2", "sin(x)^2 + cos(x)^2"));
    }
    out.extend(others(t).or_else(|| ages(t)).or_else(|| consecutive(t)).or_else(|| all_of(t)));
    out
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
            ("note a4 frequency", "440 Hz"), ("frequency of middle c", "440 * 2^(-9/12)"), ("torque 200nm at 3000 rpm power", "power of 200 N*m at 3000 rpm"), ("smallest number divisible by 1 to 10", "lcm of 1, 2, 3, 4, 5, 6, 7, 8, 9, 10"),
            ("invoice for 3 hours at 50 euros plus 19 % vat", "150 euros plus 19% vat"), ("the medians of a triangle meet in one point", "do the medians of a triangle meet in one point"), ("decibel sum 60 and 63", "add 60 dB and 63 dB"), ("a lake is 4 cm2 on a 1:50000 map, how big is it really", "4 cm^2 * 50000^2 in km^2"), ("lowest common multiple of 6 8 and 15", "lowest common multiple of 6, 8 and 15"), ("i start at 8:30 and finish at 16:45 with 30 min break, how many hours did i work", "8:30 to 16:45 with a 30 min break"),
        ] {
            assert_eq!(said(a).first().map(String::as_str), Some(b), "{a}: {:?}", said(a));
        }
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
        for (a, b) in [("two thirds of 90 plus 6", "(2/3)*90 plus 6"), ("1/3 of 90 minus 5", "(1/3)*90 minus 5"), ("binary of the letter A", "\"A\" in binary"), ("how many tablespoons in a quarter cup", "how many tablespoons in 1/4 cup"), ("three quarter cup sugar", "3/4 cup sugar"), ("double the recipe 2/3 cup", "2/3 cup * 2"), ("price per barrel of oil", "price per 1 bbl"), ("600 g pasta for 4 people how much for 7", "600 g * 7 / 4"), ("is (3,4,5) a right triangle", "is a triangle with sides 3,4,5 right"), ("what does morse ... --- ... mean", "what does \"... --- ...\" mean in morse code"), ("3 dozen eggs", "3 * 12"), ("is 5 more than 3", "is 5 greater than 3"), ("is 0.5 less than 0.4", "is 0.4 greater than 0.5"), ("price before vat of 119 at 19%", "119 including 19% tax"), ("how many ounces in a gallon", "1 gallon in fl oz"), ("12 oz in ml", "12 fl oz in ml"), ("a million minus one", "one million minus one"), ("hectares in 2 km^2", "2 km^2 in hectares"), ("teaspoons in 3 tablespoons", "3 tablespoons in teaspoons"), ("ounces in a pint", "1 pint in fl oz"), ("grams in 2 kg", "2 kg in grams"), ("5 people share 3 pizzas how much each", "3 / 5"), ("raise from 2400 to 2550 percent", "percent change from 2400 to 2550"), ("grams of butter in a stick", "1 stick butter in grams"), ("28 mpg in l per 100 km", "28 mpg in l/100km"), ("E=mc2 for 1 gram", "mass energy of 1 gram"), ("2d6", "2d6 mean"), ("Q3 graph", "draw the graph Q3"), ("size of the moon", "diameter of moon"), ("focal length of a +2 diopter lens", "focal length of a 2 diopter lens"), ("planets in order", "the 8 closest planets to the sun"), ("how much does 1000 litres of water weigh", "1000 litres * 1 kg/l in kg"), ("how many cards in a deck are red", "52/2")] {
            assert_eq!(meant(a).as_deref(), Some(b), "{a}");
        }
        for a in ["1/3 of 90", "third of may 2026", "a third side of 5", "x of 5 minus 2", "how many ounces in a pound", "raise from 19 to 21 percent", "people in france", "hectares in a square km", "12 oz in g", "5 more than 3", "119 plus 19% tax", "a quarter of the cup", "double the recipe: 300 g flour, 2 eggs", "is (0,0),(1,0),(0,1) a right triangle", "2d", "e=mc2", "|x| < 3", "letter to my landlord"] {
            assert_eq!(meant(a), None, "{a}");
        }
        for (a, b) in [("fft of [1,2]", Some("fft of {1,2}")), ("f [[1,2],[3,1]]", Some("f {{1,2},{3,1}}")), ("Sin[1]", None), ("plot [x, 2]", None), ("[1,2]", None)] {
            assert_eq!(braces(a).as_deref(), b, "{a}");
        }
        assert!(hint("bmi calculator").is_some() && hint("bmi 80 kg 1.80 m").is_none());
    }
}
