//! Sentences that nobody understood, one last time: what people type every day about things that a reader knows in other
//! words. A pair is the question to ask instead and, where something was taken for granted, a sentence that says so.
//! `early` has the few that would be answered, but not as they are meant.
use crate::teller::{first, Early, Pair, Said, Teller, Turn};
use crate::words::{fits, has_word};
use quod_num::Rat;

const DAY: &str = "The dates are those of all of the country";
const ROADS: &str = "This is the straight line. The way by road is longer, and no table of roads is known here";

const CHARGE: &str = "Nothing is lost here. A real battery takes longer, because a part of the energy turns into heat and the last part goes in slowly";

/// The pattern, the question, and what the answer has to say about how it was read
pub(crate) const LATE: &[(&str, &str, &str)] = &[
    ("is (a|an|the) * a|an string|stringed instrument", "does the dictionary put $1 under stringed instrument", ""),
    ("(how) (long) (is) (the|a) rafter (length) (for|with) (a) rise (of) # and (a) run (of) #", "hypotenuse of right triangle with legs $1 and $2", "From the ridge to the wall, without what stands over"),
    ("braking distance from|at # with|at (a) (deceleration) (of) # m/s^2|m/s2|m/s²", "($1)^2/(2*$2 m/s^2) in m", "Only the way while braking. The way until the driver reacts comes on top"),
    ("(the) torque of|for|from (a|an|the|my) # motor|engine at|with # rpm", "torque of $1 at $2 rpm", ""),
    ("(the) flow (rate) in|through (a|the) # pipe (at|with) # in|as m3|m^3|m³ per hour", "flow rate at $2 in a $1 pipe in m^3/h", ""),
    ("(the) flow (rate) in|through (a|the) # pipe (at|with) # in|as m3/h|m^3/h|m³/h", "flow rate at $2 in a $1 pipe in m^3/h", ""),
    ("average speed (if|when) i|we|you drive|go|cycle|ride|run|walk there at|with # and (come|drive|go|ride) back at|with #", "harmonic mean of $1 and $2", "The way there and back is equally long, so more time is spent at the slower speed"),
    ("(it) is # utc|gmt what time is it at|in *", "$1 utc in $2", ""),
    ("# of # on (the) * got (sick|ill|better) and # of # on (a|the) placebo (*)", "relative risk $1 of $2 and $4 of $5", "Below 1 it happens less often in the first group than with the placebo"),
    // ---------- numbers ----------
    ("(the) sqrt|square-root of #", "sqrt($1)", ""),
    ("(the) principal value (of) log|ln (of) #", "Log[$1]", "The principal value is the one with an angle above -Pi and up to Pi"),
    ("growth per|a year (from) # to # in|over|within # years", "cagr from $1 to $2 in $3 years", ""),
    ("(yearly|annual) growth (rate) (per-year) (from) # to # in|over|within # years", "cagr from $1 to $2 in $3 years", ""),
    ("(in) how many (different) ways can # people|friends|children|persons|students stand|sit|line-up|queue (up) (in|on) (a|one) line|row|queue|bench", "$1!", "Everybody has a place of their own, and every order counts"),
    ("(convert) * # in|to * time", "$2 in $1 in $3", ""),
    ("(find) (the) (any) outlier|outliers|anomaly|anomalies (in|of) (the|this) (series|data|list|values|set|sample) *", "outliers of $1", ""),
    ("how long is (the) (curve|graph) (of) * between|from x = # and|to x = #", "length of the curve $1 from x = $2 to $3", ""),
    ("arc length (of) y=ln|y=log x #..#", "length of the curve y = ln(x) from x = $1 to $2", ""),
    ("ppv (with|for|of|,) sens|sensitivity # (,) spec|specificity # (,) prev|prevalence #", "medical test $1 sensitive $2 specific prevalence $3 chance ill if positive", "PPV is the share of ill people among those with a positive result"),
    ("(what) (is) (the) solution|solutions (of|for) * mod #", "solve $1 mod $2", ""),
    ("(the) (total) wall area of (a|the|my) room # by|x # (and|,) (height|with-a-height-of) # (high|height)", "2*($1 + $2)*($3) in m^2", "Doors and windows are not taken off"),
    ("(what) (is) (the) volume of a ball|sphere with the radius of (the) earth", "volume of a sphere with radius 6371.01 km", "This is the mean radius of the Earth"),
    ("(the) current of|for|in (a|an|the) # three phase motor at|with|on # (with|at|and) (a) power factor (of) #", "three phase power $2 $1 power factor $3", ""),
    ("spring mass damper (sim|simulation)", "simulate a mass spring damper", ""),
    ("* simulation|sim", "simulate a $1", ""),
    ("(is) # (is) congruent|equivalent to # mod|modulo #", "Mod[$1 - ($2), $3] == 0", "Two numbers are congruent if their difference can be divided by $3 without a rest"),
    ("(show|draw|simulate|what-is) (me) (the) butterfly effect", "ListLinePlot[{NestList[4 # (1 - #) &, 0.3, 30], NestList[4 # (1 - #) &, 0.3001, 30]}]", "The butterfly effect is chaos: two beginnings that hardly differ soon go ways of their own. Here x becomes 4 x (1 - x) thirty times, once from 0.3 and once from 0.3001. The film of this name is found with \"tell me about the film the butterfly effect\""),
    ("(i) (have|have-got) # * and # * what's|whats|what-is the biggest|largest|greatest|highest number of identical|equal|same * (that) (i|we) (can) make", "greatest common divisor of $1 and $3", "Every one gets the same, and nothing is left over, if the number divides both"),
    ("# (a|per) year (is) how much (is) (that) per|an|a|each hour (with|at|for|if-i-work) # hours (a|per) week (and|for|,) # weeks (a|per) (year)", "$1 / ($2 * $3)", ""),
    ("how many litres|liters|gallons|l (of) (water) (does|do|are|fit) (in) (a|my|the) round pool|pond|tank (with|of) # (m|metre|meter) diameter (and|,) # (m|metre|meter) depth|deep (hold|have|take)", "volume of a cylinder with diameter $1 m and height $2 m in litres", "The depth was taken to be the same everywhere"),
    ("(how) (many) cubic yards (of) (concrete) (for|in|do-i-need-for) (a|my|the) # by|x # slab (of) (concrete) # thick|deep", "how many cubic yards of concrete for a slab $1 by $2 by $3", ""),
    ("(what) (is) (the) angle (is|of|has) (a) 1 in # ramp|slope|incline|hill|road|gradient (have)", "arctan(1/($1)) in degrees", "1 in $1 was taken as 1 up for $1 along the ground"),
    ("how many bones does|do (a|an|the) (grown|adult) human|person|man|woman|adult (being|body) have", "how many bones does a human have", ""),
    ("does * hold|work always", "$1 for all x", ""),
    ("* true false table for|of *", "truth table for $2", ""),
    ("(a|the|my) dog|cat|horse|pet eats # (of) (food) (a|per|each|every) day how long does|will|would a|the|one # (bag|sack|pack) last", "($2) / ($1)", "This is the number of days"),
    ("# dozen (eggs|rolls|cookies|donuts|bagels) and|i use|used|eat|ate|break|broke # (,) how many are|do|have left|remain (i) (have) (left)", "$1 * 12 - $2", "A dozen is 12"),
    ("(maximum) (max) heart rate max|maximum (at|for) (age) # (by|with) (the) (rule) (formula) 220 minus|- age", "max heart rate age $1", ""),
    ("(note) (the) (note) * frequency and one|an octave higher|above|up", "frequency of $1", "An octave higher is twice as much"),
    ("(the) frequency of (the) (note) * and one|an octave higher|above|up", "frequency of $1", "An octave higher is twice as much"),
    ("how many corners|vertices has|have (a|an|the) * solid", "how many corners does a $1 have", ""),
    ("how many edges has|have (a|an|the) * solid", "how many edges does a $1 have", ""),
    ("how many faces has|have (a|an|the) * solid", "how many faces does a $1 have", ""),
    ("(my|a|the) field|garden|plot|meadow (of) (is) # by|x # (,) how many hectares (is|are|does) (that|it|this) (have)", "area of a rectangle $1 by $2 in hectares", ""),
    ("(my|a|the) field|garden|plot|meadow (of) (is) # by|x # (,) how many acres (is|are|does) (that|it|this) (have)", "area of a rectangle $1 by $2 in acres", ""),
    ("does # have (an|a) (multiplicative) inverse mod|modulo #", "inverse of $1 mod $2", ""),
    ("(what) (is) (the) reliability of two|three|four|five|2|3|4|5|6 parts|components|units|machines in series with *", "reliability in series $1", ""),
    ("how many samples|units|items|parts|pieces|tests (are) (needed) to find|see|detect|catch (a|one) # defect|failure|error rate with # confidence|certainty", "how many tries for $2 chance with $1", "This is to see at least one of them"),
    ("(a|the) train|car|bus|cyclist|runner|plane|ship|boat|truck|lorry|bike|person|walker goes|travels|drives|runs|covers|flies|rides|walks|sails # in # (how-far|how-many-km|how-many-miles) does|will|would it|he|she|they go|travel|drive|get|cover|fly|run|ride|walk|sail in #", "($1) / ($2) * ($3)", "It was taken to go on at the same speed"),
    ("(a|the) # battery|source|supply with|and|across (a|an) # resistor (current)", "current through $2 at $1", ""),
    ("(what) (is) (the) mean|average of (the) first # prime (numbers)", "mean of the first $1 primes", ""),
    ("(what) (is) (the) mean|average of (the) first # primes", "Mean[Table[Prime[k], {k, 1, $1}]]", ""),
    ("(what) (is) (the) sum of # and # mod|modulo #", "($1 + $2) mod $3", ""),
    ("how do|can|would i|you do|work-out|calculate|write # divided by # on paper|by-hand", "long division $1 : $2", ""),
    ("(what) (is) (how) (much|many) (is) # of a dozen", "$1 * 12", "A dozen is 12"),
    ("how long is|are # minutes|mins", "$1 minutes in hours and minutes", ""),
    ("how long is|are # seconds|secs", "$1 seconds in minutes and seconds", ""),
    ("(a|an|the|my) * costs|cost|is # plus # vat|tax|gst (how-much-is-that|what-do-i-pay|how-much-do-i-pay|how-much-is-it|in-total)", "$2 plus $3", ""),
    ("how thick|high|tall is a stack|pile of # sheets|pages|cards|coins|books|plates (of|with|each) #", "$1 * $2", ""),
    ("how thick|high|tall is a stack|pile of # sheets|pages (of|with|each) # paper", "$1 * $2", ""),
    ("(the) sum of (all) (the) odd numbers|integers from|between # to|and #", "Total[Select[Range[$1, $2], OddQ]]", ""),
    ("(the) sum of (all) (the) even numbers|integers from|between # to|and #", "Total[Select[Range[$1, $2], EvenQ]]", ""),
    ("when|where|for-which-x|for-what-x is (the) * bigger|greater|larger|more than #", "solve $1 > $2", ""),
    ("when|where|for-which-x|for-what-x is (the) * smaller|less than #", "solve $1 < $2", ""),
    ("does|do # have # as|for (a) factor|divisor", "is $1 divisible by $2", ""),
    ("(what) (is) (the) height|elevation of (the) highest|tallest mountain (in-the-world|on-earth|of-the-world)", "highest mountain", ""),
    ("(what) (is) (the) height|elevation of (the) highest|tallest mountain in *", "highest mountain in $1", ""),
    ("(what) (is) (the) length of (the) longest river (in-the-world|on-earth|of-the-world)", "longest river", ""),
    ("(what) (is) (the) length of (the) longest river in *", "longest river in $1", ""),
    ("(draw|show) (the) (a) bode plot of|for (an|a|the) rc low pass (filter)", "bode plot of 1/(s+1)", "No values were given, so the frequency is counted in units of 1/(R C)"),
    ("(draw|show) (the) (a) bode plot of|for (an|a|the) rc high pass (filter)", "bode plot of s/(s+1)", "No values were given, so the frequency is counted in units of 1/(R C)"),
    ("how many megapixels is|are|has|does (a|an) # x|by # (pixel|pixels|px) photo|picture|image|camera|screenshot (have)", "how many megapixels is $1 x $2", ""),
    ("voltage divider from # to # (,|with|and|with-a|and-a) lower|bottom resistor|resistance (of|is|=|,) # (,|and) (what) (is|find|calculate) (the) upper|top resistor|resistance", "voltage divider $1 to $2 with $3", ""),
    ("(the) sum of a|some number and # is|equals # (what|find|which) (is) (the|it) (number)", "solve x + $1 = $2", "x is the number"),
    ("(the) product of a|some number and # is|equals # (what|find|which) (is) (the|it) (number)", "solve $1*x = $2", "x is the number"),
    ("# more than twice|double a number is|equals # (what|find|which) (is) (the|it) (number)", "solve 2*x + $1 = $2", "x is the number"),
    ("# less than twice|double a number is|equals # (what|find|which) (is) (the|it) (number)", "solve 2*x - $1 = $2", "x is the number"),
    ("# more than # times a number is|equals # (what|find|which) (is) (the|it) (number)", "solve $2*x + $1 = $3", "x is the number"),
    ("# less than # times a number is|equals # (what|find|which) (is) (the|it) (number)", "solve $2*x - $1 = $3", "x is the number"),
    ("(what) (is) (the) difference between|of (the) squares of # and #", "($1)^2 - ($2)^2", ""),
    ("(what) (is) (the) sum of (the) squares of # and #", "($1)^2 + ($2)^2", ""),
    ("x|which-number|a-number is # less|smaller than #", "$2 decreased by $1", ""),
    ("x|which-number|a-number is # more|larger|greater than #", "$2 increased by $1", ""),
    ("how many # digit|digits numbers can be made|formed|written (with|from|using) (the) (digits) 1 to 9 without repetition|repeating|repeats (digits)", "9!/(9 - $1)!", "The first digit has 9 choices, the next one less, and so on"),
    ("how do|can|to i|you|we solve (a|the) quadratic (equation|equations)", "lesson on quadratic equations", ""),
    ("(what) (is) half of # of #", "1/2 * ($1) * ($2)", ""),
    ("(what) (is) one|a third of # of #", "1/3 * ($1) * ($2)", ""),
    ("(what) (is) one|a quarter of # of #", "1/4 * ($1) * ($2)", ""),
    ("(is) * irreducible (over) (the) (rationals|rational-numbers|integers|q|z)", "factor $1", "It is irreducible if this form is the polynomial itself"),
    ("(is) * irreducible over (the) reals|real-numbers|r", "how many real solutions does $1 = 0 have", "Over the reals only polynomials of degree 1 are irreducible, and those of degree 2 without a real solution"),
    ("(the) quadratic formula in|as python (code)", "(-b + sqrt(b^2 - 4*a*c))/(2*a) as python code", "This is one of the two solutions. The other has a minus in front of the root"),
    ("hubble (law|constant) # km/s/mpc (and) (velocity|speed) # km/s (distance)", "Quantity[$2/$1, \"Mpc\"]", "Hubble's law: the distance is the speed divided by the constant"),
    ("(what) (is) # modulo #", "$1 mod $2", ""),
    ("(what) (are) (the) (list) (all) perfect numbers below|under|before|less-than|smaller-than #", "Select[Range[$1 - 1], PerfectNumberQ]", ""),
    ("(what) (are) (the) (list) (all) perfect numbers up-to|until #", "Select[Range[$1], PerfectNumberQ]", ""),
    ("collatz|hailstone (sequence|numbers|conjecture) (of|for|from|starting) (at|with|from) #", "NestWhileList[If[EvenQ[#], #/2, 3# + 1]&, $1, # != 1 &]", "Half of an even number, and three times an odd one plus 1, until 1 is reached"),
    ("how many (collatz) steps (does|do) (the) collatz (conjecture|sequence) (take|need|have) (of|for|from|with|starting) (at|with) # (to) (reach|get) (to) (1) (take|need|have)", "Length[NestWhileList[If[EvenQ[#], #/2, 3# + 1]&, $1, # != 1 &]] - 1", "Half of an even number, and three times an odd one plus 1, until 1 is reached"),
    ("(what) (is) (the) sum of (the) squares|square-numbers (of) (the) (numbers|integers) (from) # to #", "sum of n^2 from $1 to $2", ""),
    ("(what) (is) (the) sum of (the) cubes|cube-numbers (of) (the) (numbers|integers) (from) # to #", "sum of n^3 from $1 to $2", ""),
    ("(can) (you|i|we) divide|dividing (a) (number) by zero|0 (possible|allowed)", "1/0", ""),
    ("(why) can't|cannot|cant you|we|i divide by zero|0", "1/0", ""),
    ("* in|into|to (a) (single) lowest|simplest terms|form", "simplify $1", ""),
    ("# * from|of|out-of # how many (different) ways|combinations|choices", "how many ways to choose $1 from $3", "The order was taken not to matter"),
    ("(how) (much) dirt|earth|soil (do) (i|we) (dig) (get|need|is) (out) (from|for|in|of|to) (fill) (a|the) * # by|x # by|x # (deep)", "volume of a box $2 by $3 by $4", ""),
    ("# lowest|simplest terms|form", "simplify $1", ""),
    ("whats|what's (the) * simplified", "simplify $1", ""),
    ("ph (of) (a|the) (solution) with|for|when|if h+|[h+] (concentration) (of|is|=) #", "ph if h+ is $1", ""),
    ("how many square feet|foot (is|are|in) (a|an) # by|x # room|space|floor|house|garden", "area of a room $1 ft by $2 ft in square feet", "The sides were read in feet"),
    ("how many square meters|metres (is|are|in) (a|an) # by|x # room|space|floor|house|garden", "area of a room $1 m by $2 m", "The sides were read in metres"),
    ("does|do|has|have (the) (equation|polynomial) * have|has|got|get (any|some|a) real solutions|solution|roots|root|zeros", "how many real solutions does $1 have", ""),
    ("* in terms of sin|sine (x|a|t|theta) and cos|cosine (x|a|t|theta)", "expand $1", ""),
    ("y = * where does it|this|the-graph|the-line cross|hit|meet (the) x axis", "where does y = $1 cross the x axis", ""),
    ("y = * where does it|this|the-graph|the-line cross|hit|meet (the) y axis", "where does y = $1 cross the y axis", ""),
    ("(what) (is) euler's|eulers identity", "e^(i*pi) + 1 = 0", ""),
    ("(what) (is) euler's|eulers formula", "is e^(i*x) = cos(x) + i*sin(x)", "Another formula of his says of a solid with flat faces that its corners less its edges plus its faces make 2"),
    ("long division (of) # by|divided-by|into|/ #", "$1 divided by $2 with remainder", ""),
    ("(what) (is) (the) square root of # simplified|simplify", "sqrt($1)", ""),
    ("how many degrees (are) (there) in (a|an|the) * altogether|in-total|in-all", "how many degrees in a $1", ""),
    ("(what|which) (number) (is) halfway|half-way|midway between # and #", "mean of $1, $2", "Halfway is the mean of the two"),
    // ---------- measures ----------
    ("slope|gradient|incline|grade (of) # in # (as|in|to) (a) percent|percentage|%", "$1/$2 as a percentage", "The length was taken along the ground"),
    ("(what) (is) (a) roof pitch (of) # (inches) in|/ # (inches) in|to|as degrees", "arctan($1/($2)) in degrees", "The first number is how far the roof goes up, the second the length along the ground"),
    ("(what) (is) (the) weight|mass (of) (a|the) (steel|metal|iron|aluminium|aluminum|glass|wooden|concrete) plate|sheet|slab|board|block # x|by # x|by # (at|with|of) (density) # kg/m3|kg/m^3", "$1 * $2 * $3 * $4 kg/m^3 in kg", ""),
    ("how many kwh (does|do|will|would) (a|an|the) # w|watt|watts (bulb|lamp|heater|fan|fridge|device|tv|light) (bulb) use|uses|need|consume (in) (a) (month) (of) # days # hours|h (a|per|each|every) (day)", "$1 W * $2 * $3 h in kwh", "It was taken to run at full power for all of these hours"),
    ("(what) (is) (the) torque of|for (a|an|the) (electric) motor (of|with|at) # at|and # rpm", "torque of $1 at $2 rpm", ""),
    ("(how) (much) energy|heat (is) (needed|required) to evaporate|vaporize|vaporise|boil-away|boil-off # of water (at) (100) (°c|c|degrees)", "energy to evaporate $1 of water", ""),
    ("how fast is # in|as *", "$1 in $2", ""),
    ("(screen) resolution # how many megapixels", "$1 how many megapixels", ""),
    ("gear ratio # (teeth|tooth) driving|drives|to|turning # (teeth|tooth)", "gear ratio $1 $2", ""),
    ("how many seedlings|plants|trees|vines (are|fit) (there) (per|in|on) (a|one) hectare at|with (a) (spacing) (of) # by|x # (spacing|apart)", "10000 m^2 / ($1 * ($2))", "One plant for each rectangle of this size; the rows at the edge are not counted extra"),
    ("how much water (do) (i) (need) for # g|grams (of) (dry) rice at|with (a) (ratio) (of) # to 1", "$1 g * $2 in g", "The ratio was taken by weight"),
    ("(stairs|staircase) (with) (a) (total) rise (of) # with|and|over # risers|steps|stairs (,) how high is each (riser|step|one)", "$1 / $2 in cm", ""),
    ("knitting (gauge|tension) (of) # stitches per|in|to|over # (,) how many (stitches) for|in|over|to #", "$1 * ($3) / ($2)", "A number of stitches is whole, so take the nearest one that fits the pattern"),
    ("(straight) (line) depreciation of # over # years (with) (a) salvage|residual|scrap (value) (of) # (straight-line)", "($1 - $3) / ($2)", "The same amount every year, in the money of the question"),
    ("(what) (is) (what's|whats) (the) time (is) (it) in * when|if it-is|it's|its # in *", "$2 in $3 in $1", ""),
    ("gpa with|of|for * (,) each|all # credits|credit|hours", "gpa of $1", "All courses count the same, because they have the same credits"),
    ("(what) (is) absolute zero (in) (celsius)", "0 kelvin in celsius", ""),
    ("(what) (is) absolute zero in|to fahrenheit|f", "0 kelvin in fahrenheit", ""),
    ("(at) (what|which) temperature (at) (where) (is|are|do|does) celsius|c and|equal|equals|= (to) fahrenheit|f (the|meet|be) (same|equal|meet)", "solve x = 9x/5 + 32", "x degrees Celsius are 9x/5 + 32 degrees Fahrenheit"),
    ("(when|where) (is|are|do|does) celsius and|equal|equals (to) fahrenheit (the|meet|be|are) (same|equal|meet)", "solve x = 9x/5 + 32", "x degrees Celsius are 9x/5 + 32 degrees Fahrenheit"),
    ("* in decimal hours|hour", "$1 in hours", ""),
    ("* to|as|into decimal hours|hour", "$1 in hours", ""),
    ("(how) (many) bpm (is|for|if|of|with|from) (one|a|1) beat every|per|each|lasting # seconds|second|s|sec", "60/$1", "A minute has 60 seconds, and this is the number of beats in it"),
    ("(how) (many) (loud) (is|are) (decibels|decibel|db) (of|are|is) two # db|decibel|decibels (sounds|sources|speakers|noises|machines) (together|combined|at) (once)", "add $1 dB and $1 dB", ""),
    ("(what) (is) (the) diagonal (length) (of|for) (a|an|the) # screen|display|monitor|tv|image|picture|photo|frame", "diagonal of a rectangle $1", ""),
    ("(euler) (buckling|critical) (buckling|critical) load (of|for) (a|an) * column|rod|strut|bar *", "buckling load of a $1 column $2", ""),
    ("(what) (is) (the) angle|slope|steepness (of) (a|an|the) ramp|slope|incline|roof # high|tall|up|rise (and|over) # long|along|run", "arctan($1/($2)) in degrees", "The length was taken along the ground. Taken along the slope it is the arcsine instead, which differs little for a gentle slope"),
    ("(how) (long) (does|will) (it) (take) (to) (battery) charge|charging (time) (for|of) (a|an|the) # mah (battery) (at|with|from) # ma|milliamps (charger)", "$1 mAh / $2 mA in hours", CHARGE),
    ("(how) (long) (does|will) (it) (take) (to) (battery) charge|charging (time) (for|of) (a|an|the) # mah (battery) (at|with|from) # a|amp|amps (charger)", "$1 mAh / $2 A in hours", CHARGE),
    // ---------- money ----------
    ("(how) (to) take|get|work-out|remove (the) vat|tax|gst out|off (of|from) # at|of #", "net price from $1 gross with $2 vat", ""),
    ("(what) (is) (the) price without|before|excluding # vat|tax|gst if (it|the) (price|total) (is) # with (it|vat|tax|gst)", "net price from $2 gross with $1 vat", ""),
    ("# discount|off (and) then (a|another|an) (extra|further|additional) # (more|off|discount) (off|discount) (on|of|from) #", "$3 * (1 - ($1)) * (1 - ($2))", "The second discount is taken of the price that is left after the first"),
    ("(how) (much) (will|is) (saving|save|saved|putting|investing|invest) # (saved) a|per|every|each month (be) (worth) after|over # years at #", "save $1 a month for $2 years at $3", ""),
    ("(what) (is) (the) (total) cost|price of|for # * at # (a|per|each) (*)", "$1 * $3", "The price was read as the price of one and not of all"),
    ("profit (on|from|of|with) # (shares|items|units|pieces|stocks) bought (at|for) # (and) sold (at|for) #", "$1 * ($3 - $2)", "The prices were read as those of one"),
    ("(how) (much) (is) (if) (i) putting|investing|put|invest # a|per|every|each month for # years at|with #", "save $1 a month for $2 years at $3", ""),
    ("(electricity|power) (cost|bill|price) (of|for) # kwh at|x|times # (a|per) (kwh)", "$1 * $2", "The price was read as that of one kWh"),
    ("(cost) (of) (led|light) (bulb) (lamp) (energy|electricity|power) (use|consumption) (of) (a) # (led|light|lamp|bulb) (bulb) # hours a|per|every|each day (for) (a|per|one) year", "$1 bulb $2 hours a day for a year", ""),
    ("(what) (is|will|would) (my|the) (be) (my) (the) take-home|net pay|salary|income (on|for|of|from|with) # in (the) *", "income tax on $1 in $2", ""),
    ("(what) (is) (the) (income) tax (do) (i) (pay) on|of # (salary|income|a-year) in|for (the) *", "income tax on $1 in $2", ""),
    ("(how) (much) (income) tax (is) on # (income|salary) in (the) *", "income tax on $1 in $2", ""),
    // ---------- time ----------
    ("how fast is # in # in *", "$1 in $2 in $3", ""),
    ("(for) how long|many (days) have|am|has|is i|he|she been|old alive (for) if|when i|he|she (was) (were) born (on) *", "how many days from $1 to today", ""),
    ("how many days (old) (am|have|is) (i|he|she) (been) (alive|old) (if|when) (i|he|she) (was|were) born (on) *", "how many days from $1 to today", ""),
    ("(i) sleep|slept|work|worked|go-to-bed|went-to-bed at|from # (and) (until|till|to) (wake|woke|get|got|finish|finished|stop|stopped) (up) (at) # (,) how long|many (hours) (do|did) (i) (sleep|work) (sleep|work)", "$1 to $2", ""),
    ("utc|gmt (time) now", "time in utc", ""),
    ("current utc|gmt (time)", "time in utc", ""),
    // ---------- things and people ----------
    ("(what) (color|colour) (do|does|will) (you|i|we|it) (get|make) (by|when|if|from|with) (you|i|we) mixing|mix|combining|combine * and|with *", "mix $1 and $2", ""),
    ("what|which color|colour (do|does) * and|plus * make|give", "mix $1 and $2", ""),
    ("(what|which) element (is|has) (the) (symbol|with) (symbol) *", "element with symbol $1", ""),
    ("which|what country has (the|its) capital (city) (of) *", "country with capital $1", ""),
    ("(what|which) country is * the capital (city) of", "country with capital $1", ""),
    ("(when) (is) mothers|mother's day (in) # (in) (the) us|usa|united-states|america", "mother's day $1", ""),
    ("(when) (is) fathers|father's day (in) # (in) (the) us|usa|united-states|america", "father's day $1", ""),
    ("(race) (time) (for) # from (a) # (run|race) in #", "predict $1 time from $2 in $3", ""),
    ("(a) positive test (,) # ill|sick|infected|prevalence (,) # sensitivity|sensitive (,) (and) # specificity|specific", "medical test $2 sensitive $3 specific prevalence $1 chance ill if positive", ""),
    ("lever (with) # at # (,) (and) (the) load|weight (at) #", "$1 * $2 / ($3)", "The load that this force balances, with the distances taken from the pivot"),
    ("(the) (a) temperature|length|distance|weight|mass|height|volume|speed|pressure|area (of) # in|to|as *", "$1 in $2", ""),
    ("logistic growth (with) k (=|is) # p0|n0 (=|is) # r (=|is) # t (=|is) #", "logistic growth from $2 capacity $1 rate $3 after $4", "K is the most that there can be, P0 where it begins, r the rate and t the time"),
    ("(*) grew|grows|grow|increased|increases from # to # in # (what|how) (is|long) (the|is) (its|the) doubling time", "doubling time from $2 to $3 in $4", ""),
    ("cooling|cool (of) (a|an|the) (cup) (of) * from # to # (degrees) in # in a room of|at # (degrees) (,) when is it #", "coffee cools from $2 to $3 in $4 in a room of $5 when is it $6", ""),
    ("spring constant (with|for|of) # n|newton|newtons (and) (stretch|extension) #", "spring constant from force $1 N and extension $2", ""),
    ("(frequency|pitch) (of) (a|an) # hz * coming|approaching (towards) (me|us) (at) #", "doppler $1 hz source approaching at $3", ""),
    ("(a|my|the) * reads|shows|measured # °c|c|°f|f * should be # °c|c|°f|f (what|find) (is) (the) percent|percentage error", "percent error of $2 against $4", "On another scale of temperature the share would be another one, because its zero lies elsewhere"),
    ("how old is the *", "when was the $1 made", "Read as when it was made"),
    ("wien|wien's (at|for|of) # k|kelvin", "wien's law $1 K", ""),
    ("(how) (far) (is) (it) (from) * to * by|via|in|on car|road|train|bus|bike|foot|rail|driving", "distance between $1 and $2", ROADS),
    ("how many films|movies did|has * direct|directed|make|made", "films directed by $1", "The list has the well-known ones only"),
    ("(what) (is) (the) difference between|of (a|an|the) * and|vs (a|an|the) *", "difference between the words $1 and $2", "Read as the meanings of the two words"),
    ("(what's|whats) (the) difference between (a|an|the) * and|vs (a|an|the) *", "difference between the words $1 and $2", "Read as the meanings of the two words"),
    ("is (a|an|the) * a|an (kind|type|sort|form) (of) (a|an) *", "does the dictionary put $1 under $2", "This is what the dictionary says"),
    ("(convert) (the) (this) (text) markdown * to|into|as html", "markdown to html: $1", ""),
    ("frequency|pitch|hertz of (a|the) * sharp in (the) # octave", "frequency of $1 sharp $2", ""),
    // ---------- one word away from a question that is known ----------
    ("bowling (score) (of|with|for) (all|only|12|twelve) strikes", "bowling score X X X X X X X X X X X X", ""),
    ("(tempo) # bpm how long is|does|lasts (one|a) bar|measure (in) (4/4) (last|take)", "duration of a bar at $1 bpm", "A bar of four beats"),
    ("(what) (is) (the) hubble (constant|parameter|law|value|hubble's) (value|constant)", "recession speed at 1 Mpc", "Hubble's law: the speed is the constant times the distance, so this speed at one megaparsec is the constant"),
    ("flow through|in (a) # pipe|tube|hose at|with #", "flow rate at $2 in a $1 pipe", ""),
    ("(how) (much) energy|heat (is|does) (it) (needed|required|take|takes) (to) evaporate|vaporize|vaporise|boil-away|boil-off # (of) water at 100 (°) (°c|c|degrees|celsius)", "energy to evaporate $1 of water", ""),
    ("(how) (many) hertz|hz (is) (a|an|the) (note) * in (the) first octave", "frequency of $1 1", ""),
    ("(how) (many) hertz|hz (is) (a|an|the) (note) * in (the) second octave", "frequency of $1 2", ""),
    ("(how) (many) hertz|hz (is) (a|an|the) (note) * in (the) third octave", "frequency of $1 3", ""),
    ("(how) (many) hertz|hz (is) (a|an|the) (note) * in (the) fourth octave", "frequency of $1 4", ""),
    ("(how) (many) hertz|hz (is) (a|an|the) (note) * in (the) fifth octave", "frequency of $1 5", ""),
    ("(how) (many) hertz|hz (is) (a|an|the) (note) * in (the) sixth octave", "frequency of $1 6", ""),
    ("what does repmat|linspace|bsxfun|meshgrid do", "$0 in matlab", ""),
];
const ENDS: &[(&str, &str)] = &[("uk", "london"), ("united kingdom", "london"), ("england", "london"), ("britain", "london"), ("great britain", "london"), ("scotland", "london"), ("ireland", "dublin"), ("germany", "berlin"), ("france", "paris"), ("spain", "madrid"), ("italy", "rome"), ("netherlands", "amsterdam"), ("austria", "vienna"), ("poland", "warsaw"), ("sweden", "stockholm"), ("norway", "oslo"), ("switzerland", "zurich"), ("greece", "athens")];
const MONTHS: [&str; 12] = ["january", "february", "march", "april", "may", "june", "july", "august", "september", "october", "november", "december"];

fn number(t: &str) -> bool {
    t.parse::<f64>().is_ok() && t.contains(|c: char| c.is_ascii_digit())
}
fn numbers(t: &str) -> Option<Vec<&str>> {
    let v: Vec<&str> = t.split([' ', ',']).filter(|x| !x.is_empty()).collect();
    v.iter().all(|x| number(x)).then_some(v)
}
/// What these words name has at most three words and no number.
fn thing(t: &str) -> bool {
    t.split(' ').count() < 4 && t.chars().all(|c| c.is_alphabetic() || " '-".contains(c)) && !has_word(t, &["my", "your", "his", "her", "this", "that", "and", "or"])
}

fn put(to: &str, c: &[&str], t: &str) -> String {
    c.iter().enumerate().fold(to.to_string(), |s, (k, x)| s.replace(&format!("${}", k + 1), x.trim_matches(|c| matches!(c, ',' | '"' | '\u{201c}' | '\u{201d}')).trim_end_matches('.'))).replace("$0", t)
}
/// For every wording that makes the question `made` from `t`: the words that neither it nor its note has a place for.
pub(crate) fn ways(t: &str, made: &str) -> Vec<Vec<String>> {
    let t = t.trim().trim_end_matches(ENDINGS);
    let rows = LATE.iter().filter(|r| made.starts_with(r.1.split('$').next().unwrap_or("")));
    rows.flat_map(|(p, to, note)| fits(t, p).into_iter().filter(|c| put(to, c, t) == made).map(|c| crate::said::unused(&format!("{to} {note}"), &c).into_iter().map(String::from).collect()).collect::<Vec<_>>()).collect()
}
const ENDINGS: [char; 4] = ['?', '.', '!', ' '];
/// Read in small letters. All that are understood are tried, in this order.
pub(crate) const LATER: &[Teller] = &[
    Teller { name: "large", specimen: "a quarter of a million", read: |t| large(t).into() },
    Teller { name: "roman", specimen: "what is mcmxcix", read: |t| roman(t).into() },
    Teller { name: "quarter", specimen: "what quarter is august in", read: |t| quarter(t).into() },
    Teller { name: "square", specimen: "quadradic x2+3x-4=0", read: |t| square(t).into() },
    Teller { name: "hexadecimal", specimen: "hex ff + 1", read: |t| hexadecimal(t).into() },
    Teller { name: "rows", specimen: "inverse of matrix 2 1 / 5 3", read: |t| rows(t).into() },
    Teller { name: "labelled", specimen: "height 150,160,170 weight 50,60,65 correlation", read: |t| labelled(t).into() },
    Teller { name: "ratio", specimen: "16:9 width 1280 height", read: |t| ratio(t).into() },
    Teller { name: "no_end", specimen: "limit (1+1/n)^n", read: |t| no_end(t).into() },
    Teller { name: "clocks", specimen: "when do the clocks change in the uk in 2027", read: |t| clocks(t).into() },
    Teller { name: "tint", specimen: "is 00ff00 green", read: |t| tint(t).into() },
    Teller { name: "office", specimen: "king of spain", read: |t| office(t).into() },
    Teller { name: "inside", specimen: "is (1,2) inside the circle x^2 + y^2 = 9", read: |t| inside(t).into() },
    Teller { name: "model", specimen: "scale 1:87 of 25 m", read: |t| model(t).into() },
    Teller { name: "taylor", specimen: "maclaurin series of tan x up to x^7", read: |t| taylor(t).into() },
    Teller { name: "turn", specimen: "i am facing north and turn 270 degrees clockwise which way do i face", read: |t| turn(t).into() },
    Teller { name: "crew", specimen: "3 painters need 8 hours, how long do 6 painters need", read: |t| crew(t).into() },
    Teller { name: "before", specimen: "a jumper costs 45 after a rise of 12.5% what did it cost before", read: |t| before(t).into() },
    Teller { name: "tin", specimen: "i have a 20 cm round cake tin and want to use a 25cm one, how much more mixture", read: |t| tin(t).into() },
    Teller { name: "hydration", specimen: "baker's percentage 500 g flour 340 g water hydration", read: |t| hydration(t).into() },
    Teller { name: "basin", specimen: "pool 10 by 4 m 1.5 m deep how long to fill at 20 litres a minute", read: |t| basin(t).into() },
    Teller { name: "bricks", specimen: "how many bricks for a wall 4m by 2.5m at 60 bricks per square metre", read: |t| bricks(t).into() },
    Teller { name: "stops", specimen: "f/2.8 to f/5.6 how many stops", read: |t| stops(t).into() },
    Teller { name: "fibonacci", specimen: "fibonacci numbers up to 100", read: |t| fibonacci(t).into() },
    Teller { name: "power", specimen: "derivative of e^2x", read: |t| power(t).into() },
    Teller { name: "wired", specimen: "make a graph with nodes a b c and edges ab bc", read: |t| wired(t).into() },
    Teller { name: "filled", specimen: "determinant of 3x3 matrix 1 2 3 4 5 6 7 8 10", read: |t| filled(t).into() },
    Teller { name: "steam", specimen: "enthalpy of steam at 0.035 bar and 300 K", read: |t| steam(t).into() },
    Teller { name: "side_by_side", specimen: "parallel resistance of 100 220 and 470 ohm", read: |t| side_by_side(t).into() },
    Teller { name: "logic", specimen: "is not (p or q) logically equivalent to not p and not q", read: |t| logic(t).into() },
    Teller { name: "fitted", specimen: "standard error of the slope for (1,2), (2,3), (3,5), (4,4)", read: |t| fitted(t).into() },
    Teller { name: "stairs", specimen: "angle of stairs with 18 cm rise and 28 cm going", read: |t| stairs(t).into() },
    Teller { name: "screen", specimen: "55 inch tv 16:9 how wide and high", read: |t| screen(t).into() },
    Teller { name: "opposite", specimen: "angle opposite side 8 in a triangle with sides 5 7 8", read: |t| opposite(t).into() },
    Teller { name: "divider", specimen: "voltage divider 12 V with 1k and 2k, voltage over the 2k", read: |t| divider(t).into() },
    Teller { name: "factors", specimen: "full factorial design with heat 20, 30; time 5, 10, 15", read: |t| factors(t).into() },
    Teller { name: "repaired", specimen: "if a machine works today it works tomorrow with 90%, if broken it is repaired with 60%, how often does it work in the long run", read: |t| repaired(t).into() },
    Teller { name: "capable", specimen: "cp with limits 9 and 11 and sigma 0.25", read: |t| capable(t).into() },
];
pub fn late(t: &str) -> Vec<Said> {
    let t = t.trim().trim_end_matches(ENDINGS);
    if t.len() > 300 || t.contains('\n') {
        return vec![];
    }
    let low = t.to_lowercase();
    let mut out: Vec<Said> = LATER.iter().filter_map(|x| (x.read)(&low).said().map(|s| s.by("later", x.name))).collect();
    out.extend(joined(t).map(|s| Said::from(s).by("later", "joined")));
    out.extend(crate::tales::retold(t).map(|s| s.by("later", "tales")));
    for (p, to, note) in LATE {
        let named = to.contains("the words") || to.contains("dictionary");
        // What stands for a number is a number, perhaps with its unit
        let short = |c: &[&str]| p.split(' ').filter(|x| x.contains(['#', '*'])).zip(c).all(|(x, v)| !x.contains('#') || v.split(' ').count() < 5 && !v.starts_with(char::is_alphabetic));
        for c in fits(t, p).into_iter().filter(|c| short(c) && (!named || c.iter().all(|x| thing(x)))).take(3) {
            out.push(Said::from((put(to, &c, t), (!note.is_empty()).then(|| put(note, &c, t)))).by("late", p));
        }
    }
    out
}
/// A number and what stands behind it: "18 cm", "18cm"
fn measure(t: &str) -> Option<(&str, &str)> {
    let k = t.find(|c: char| !c.is_ascii_digit() && c != '.').unwrap_or(t.len());
    number(&t[..k]).then(|| (&t[..k], t[k..].trim()))
}
/// "angle of stairs with 18 cm rise and 28 cm going"
fn stairs(t: &str) -> Option<Pair> {
    let c = fits(t, "(what) (is) (the) angle|slope|steepness (of) (the|a|my) stairs|staircase|steps with (a) # rise|riser|high (and|,) (a) # going|run|tread|deep").into_iter().next()?;
    let ((a, u), (b, v)) = (measure(c[0])?, measure(c[1])?);
    (u == v).then(|| (format!("arctan({a}/{b}) in degrees"), None))
}
/// "55 inch tv 16:9 how wide and high": the size of a screen is its diagonal.
fn screen(t: &str) -> Option<Pair> {
    let t = t.replace("a 16:9 ", "").replace("16:9 ", "").replace(" 16:9", "");
    let c = fits(&t, "(a|the) # tv|screen|monitor|television|display how wide (is) (it) (and) (how) (high|tall)").into_iter().next().or_else(|| fits(&t, "how wide (and) (how) (high|tall) is a|an|the|my # tv|screen|monitor|television|display").into_iter().next())?;
    let (n, u) = measure(c[0])?;
    matches!(u, "inch" | "in" | "-inch" | "inches" | "\"" | "cm").then(|| (format!("N[{{\"wide\" -> {n}*16/Sqrt[16^2 + 9^2], \"high\" -> {n}*9/Sqrt[16^2 + 9^2]}}, 5]"), Some(format!("In {}. The size of a screen is its diagonal, and 16:9 is its width to its height", if u == "cm" { "cm" } else { "inches" }))))
}
/// "angle opposite side 8 in a triangle with sides 5 7 8", by the law of cosines
fn opposite(t: &str) -> Option<Pair> {
    let c = fits(t, "(what) (is) (the) angle opposite (of) (the) (side) # in|of (a|the) triangle (with) (the) (sides) * (,|and) # (,|and) #").into_iter().find(|c| c.iter().all(|x| number(x)))?;
    let k = (1..4).rev().find(|k| c[*k] == c[0])?;
    let side: Vec<&str> = (1..4).filter(|j| *j != k).map(|j| c[j]).collect();
    Some((format!("arccos((({a})^2 + ({b})^2 - ({c})^2)/(2*{a}*{b})) in degrees", a = side[0], b = side[1], c = c[0]), Some("By the law of cosines".into())))
}
/// "voltage divider 12 V with 1k and 2k, voltage over the 2k": the resistor that is asked for comes second.
fn divider(t: &str) -> Option<Pair> {
    let c = fits(t, "voltage divider (of|with|from) # with|of|and|, # and|, # (,) (the|what-is-the) voltage over|across (the) #").into_iter().find(|c| c.iter().all(|x| x.split(' ').count() < 3))?;
    let (a, b) = if c[3] == c[2] { (c[1], c[2]) } else if c[3] == c[1] { (c[2], c[1]) } else { return None };
    Some((format!("voltage divider {} with {a} and {b}", c[0]), Some(format!("This is the voltage over the resistor of {b}"))))
}
/// "full factorial design with temperature 20, 30 and pressure 1, 2, 3": a name and its values, one after the other.
fn factors(t: &str) -> Option<Pair> {
    let c = fits(t, "(a|make-a) (full) factorial (design|plan|experiment) with|for|of *").into_iter().next()?;
    let mut v: Vec<(String, Vec<&str>)> = vec![];
    for w in c[0].split([' ', ',', ':', ';']).filter(|w| !w.is_empty()) {
        match v.last_mut() {
            Some(x) if number(w) => x.1.push(w),
            Some(x) if x.1.is_empty() => { x.0 += " "; x.0 += w }
            _ if number(w) => return None,
            _ if w == "and" => {}
            _ => v.push((w.into(), vec![])),
        }
    }
    (v.len() > 1 && v.iter().all(|x| x.1.len() > 1 && !x.0.contains(' '))).then(|| (format!("factorial design {}", v.iter().map(|(n, l)| format!("{n}: {}", l.join(", "))).collect::<Vec<_>>().join("; ")), None))
}
/// "cp with limits 9 and 11 and sigma 0.25": the mean is not named, and Cp does not need it.
fn capable(t: &str) -> Option<Pair> {
    let c = fits(t, "(what) (is) (the) (process) (capability) (index) cp (with|for|of) (the) limits (of) # and|to # (,|and|with) (a) sigma|sd|standard-deviation (of|=) #").into_iter().find(|c| c.iter().all(|x| number(x)))?;
    let mean = (c[0].parse::<f64>().ok()? + c[1].parse::<f64>().ok()?) / 2.0;
    Some((format!("cp with mean {mean}, sigma {} and limits {} and {}", c[2], c[0], c[1]), Some("Cp does not depend on the mean. It was put in the middle, and Cpk is the same there".into())))
}
/// "if a machine works today it works tomorrow with 90%, if broken it is repaired with 60%, how often does it work in the long run"
fn repaired(t: &str) -> Option<Pair> {
    let c = fits(t, "if (a|the) machine works|runs today it works|runs tomorrow with (probability) # (and) if (it) (is) broken it is repaired with (probability) # (,) how often|much (of) (the) (time) does it work|run in (the) (long) (run)").into_iter().next()?;
    let p = |x: &str| x.trim_end_matches(|c: char| c == '%' || c == ',').parse::<f64>().ok().filter(|n| x.contains('%') && (0.0..=100.0).contains(n)).map(|n| n / 100.0);
    let (a, b) = (p(c[0])?, p(c[1])?);
    Some((format!("steady state of the markov chain {{{{{a}, {}}}, {{{b}, {}}}}}", (100.0 - a * 100.0).round() / 100.0, (100.0 - b * 100.0).round() / 100.0), Some("The first number is the part of the days on which it works, the second the part on which it is broken".into())))
}
/// "a quarter of a million" and "250 thousand" in digits
fn large(t: &str) -> Option<Pair> {
    let w: Vec<&str> = t.split(' ').collect();
    let mut out: Vec<String> = vec![];
    let mut k = 0;
    while k < w.len() {
        let zeros = w.get(k + 1).and_then(|n| [("thousand", 3), ("million", 6), ("billion", 9), ("trillion", 12)].iter().find(|x| x.0 == *n)).map(|x| x.1);
        let n = if matches!(w[k], "a" | "one") { "1" } else { w[k] };
        match zeros.filter(|_| n.bytes().all(|b| b.is_ascii_digit() || b == b'.') && number(n)) {
            Some(z) => {
                let (whole, part) = n.split_once('.').unwrap_or((n, ""));
                let part = part.trim_end_matches('0');
                out.push(format!("{whole}{part}{}", "0".repeat(usize::checked_sub(z, part.len())?)).trim_start_matches('0').to_string());
                k += 2;
            }
            None => {
                out.push(w[k].into());
                k += 1;
            }
        }
    }
    let q = out.join(" ");
    let part = [("a half of ", "1/2"), ("half of ", "1/2"), ("half ", "1/2"), ("a third of ", "1/3"), ("a quarter of ", "1/4"), ("quarter of ", "1/4"), ("three quarters of ", "3/4"), ("two thirds of ", "2/3"), ("a tenth of ", "1/10")].iter().find_map(|(p, f)| Some(format!("{f} of {}", q.strip_prefix(p)?)));
    (q != t).then(|| (part.unwrap_or(q), None))
}
/// "what is mcmxcix"
fn roman(t: &str) -> Option<Pair> {
    let w = t.rsplit(' ').next().filter(|w| w.len() > 2 && crate::plainly::roman(&w.to_uppercase()))?;
    matches!(t[..t.len() - w.len()].trim(), "" | "what is" | "what number is" | "convert" | "roman numeral" | "the roman numeral" | "what is the roman numeral").then(|| (format!("what is {}", w.to_uppercase()), None))
}
fn quarter(t: &str) -> Option<Pair> {
    let c = fits(t, "(what|which) quarter (of) (the) (year) is|has * (in)").into_iter().next()?;
    let m = MONTHS.iter().position(|m| *m == c[0].trim_matches(|c: char| c.is_ascii_digit() || c == ' '))? + 1;
    Some((format!("Ceiling[{m}/3]"), Some("The quarter of the calendar year. The business year of a firm or a country can begin in another month".into())))
}
/// In "x2 + 5x + 6 = 0" the 2 stands for a square: with x beside it, x2 is no name of its own.
fn square(t: &str) -> Option<Pair> {
    let x = t.find("x2").filter(|_| !t.contains("x1") && !t.contains("x3") && t.contains('='))?;
    let rest = t.replace("x2", "");
    let ends = !t[x + 2..].starts_with(|c: char| c.is_alphanumeric() || c == '^');
    (ends && rest.contains('x')).then(|| {
        let at = t.find(|c: char| c.is_ascii_digit() || c == '-').map_or(x, |k| k.min(x));
        (format!("solve {}", t[at..].replace("x2", "x^2")), Some("x2 was read as x^2".into()))
    })
}
/// "is (1,2) inside the circle x^2 + y^2 = 9"
fn inside(t: &str) -> Option<Pair> {
    let c = fits(t, "is (the) (point) * inside|outside|in|on (the|a) (of) (the) circle|ellipse (of) *").into_iter().next()?;
    let (x, y) = c[0].strip_prefix('(')?.strip_suffix(')')?.split_once(',').filter(|(x, y)| number(x.trim()) && number(y.trim()))?;
    let (l, r) = c[1].split_once('=').filter(|(l, r)| number(r.trim()) && l.chars().all(|c| "xy0123456789.^+*/-() ".contains(c)))?;
    let sign = if has_word(t, &["inside", "in"]) { "<" } else if has_word(t, &["outside"]) { ">" } else { "=" };
    Some((format!("{} {sign} {}", l.trim().replace('x', &format!("({})", x.trim())).replace('y', &format!("({})", y.trim())), r.trim()), Some(format!("The point was put into the left side, and {sign} {} is what was asked", r.trim()))))
}
/// "join a, b, c with dashes" and "split "a,b,c" at the comma"
fn joined(t: &str) -> Option<Pair> {
    const SIGNS: [(&str, &str); 12] = [("dash", "-"), ("hyphen", "-"), ("comma", ","), ("space", " "), ("underscore", "_"), ("slash", "/"), ("semicolon", ";"), ("colon", ":"), ("dot", "."), ("point", "."), ("plus", "+"), ("bar", "|")];
    let sign = |w: &str| SIGNS.iter().find(|s| w == s.0 || w.strip_prefix(s.0).is_some_and(|r| matches!(r, "s" | "es"))).map(|s| s.1);
    if let Some(c) = fits(t, "join * with|by|using (a|the) *").into_iter().find(|c| c[0].contains(',') && !c[0].contains(['"', '[', '{']) && !has_word(c[0], &["not"])) {
        let parts: Vec<String> = c[0].split(',').map(|p| format!("\"{}\"", p.trim().trim_start_matches("and "))).collect();
        return Some((format!("StringRiffle[{{{}}}, \"{}\"]", parts.join(", "), sign(c[1])?), None));
    }
    let c = fits(t, "split * at|on|by (the|a|every|each) *").into_iter().find(|c| c[0].len() > 2 && c[0].starts_with('"') && c[0].ends_with('"') && c[0].matches('"').count() == 2)?;
    Some((format!("StringSplit[{}, \"{}\"]", c[0], sign(c[1])?), None))
}
/// "taylor series of cos x to x^4"
fn taylor(t: &str) -> Option<Pair> {
    let c = fits(t, "maclaurin|taylor (series|polynomial|expansion) (of|for) * to|up-to|until (the) (term) (in) *").into_iter().next()?;
    let n = c[1].split_once('^').filter(|(x, n)| x.len() == 1 && n.parse::<u8>().is_ok_and(|n| n < 30))?.1;
    Some((format!("taylor series of {} to order {n}", c[0]), None))
}
/// "i am facing north and turn 270 degrees clockwise which way do i face"
fn turn(t: &str) -> Option<Pair> {
    const WINDS: [&str; 8] = ["north", "north-east", "east", "south-east", "south", "south-west", "west", "north-west"];
    let c = fits(t, "(if) (i) (am|i'm) facing|face * (and) (i) turn # (degrees|°) clockwise|anticlockwise|anti-clockwise|counterclockwise|right|left (,) which|what way|direction (do|am|will) i (face|facing) (now)").into_iter().next()?;
    let from = WINDS.iter().position(|w| *w == c[0] || w.replace('-', "") == c[0])? as i64;
    let by = c[1].trim_end_matches('°').parse::<i64>().ok().filter(|n| n % 45 == 0 && n.abs() < 100_000)? / 45;
    let right = has_word(t, &["clockwise", "right"]) && !t.contains("anti");
    let to = WINDS[(from + if right { by } else { -by }).rem_euclid(8) as usize];
    Some((format!("\"{to}\""), Some(format!("From {} by {} degrees to the {}", c[0], c[1].trim_end_matches('°'), if right { "right" } else { "left" }))))
}
/// "if 3 workers take 8 days how long do 4 workers take"
fn crew(t: &str) -> Option<Pair> {
    let c = fits(t, "(if) # workers|men|people|painters|builders|machines|pumps|taps take|need # days|hours|minutes|weeks (,) how long|many (days|hours|minutes|weeks) do|will|would # (workers|men|people|painters|builders|machines|pumps|taps) take|need").into_iter().find(|c| c.iter().all(|x| number(x)))?;
    let unit = ["days", "hours", "minutes", "weeks"].into_iter().find(|w| has_word(t, &[w]))?;
    Some((format!("{} * {} {unit} / ({})", c[0], c[1], c[2]), Some("All were taken to work equally fast and not to be in each other's way".into())))
}
/// "a jumper costs 45 after a rise of 12.5% what did it cost before"
fn before(t: &str) -> Option<Pair> {
    let c = fits(t, "* costs|cost|is # after (a|an) rise|increase|fall|drop|cut|reduction|discount of # (,) what did|was (it|the) (price) (cost) before").into_iter().find(|c| !c[0].contains(|c: char| c.is_ascii_digit()))?;
    let p = c[2].strip_suffix('%').or(c[2].strip_suffix(" percent")).filter(|p| number(p.trim()))?.trim();
    let sign = if has_word(t, &["rise", "increase"]) { '+' } else { '-' };
    Some((format!("{} / (1 {sign} {p}/100)", c[1]), Some("The percentage is one of the price before".into())))
}
/// "i have a 20 cm round cake tin and want to use a 25cm one, how much more mixture"
fn tin(t: &str) -> Option<Pair> {
    let c = fits(t, "(i) (have|have-got) (a) # (round|square) (cake) tin|pan (and|but) (i) (want|need|have) (to) (use) (a) # (round|square) one|tin|pan (,) how much more (mixture|batter|dough|cake) (do) (i) (need)").into_iter().next()?;
    Some((format!("({} / ({}))^2", c[1], c[0]), Some("This is how many times as much is needed for the same height of the cake: both sides grow, so the ratio counts twice".into())))
}
/// "baker's percentage 500 g flour 340 g water hydration"
fn hydration(t: &str) -> Option<Pair> {
    let c = fits(t, "(baker's|bakers) (percentage|percent) (hydration) (of|for|with) # flour (and|,) # water (hydration)").into_iter().next().filter(|_| has_word(t, &["hydration"]) || t.starts_with("baker"))?;
    let cut = |x: &str| { let k = x.find(|c: char| !c.is_ascii_digit() && c != '.').unwrap_or(x.len()); (x[..k].to_string(), x[k..].trim().to_string()) };
    let ((f, a), (w, b)) = (cut(c[0]), cut(c[1]));
    (a == b).then(|| (format!("{w}/{f} as a percentage"), Some("In baker's percentages the flour is 100 %".into())))
}
/// "pool 10 by 4 m 1.5 m deep how long to fill at 20 litres a minute"
fn basin(t: &str) -> Option<Pair> {
    let c = fits(t, "(a) pool|tank|pond|basin (of) # by|x # (and) # deep|high (,) how long (does|will) (it) (take) to fill at|with # litres|liters|l|gallons (a|per|every) minute|hour").into_iter().find(|c| c[2].starts_with(|c: char| c.is_ascii_digit()))?;
    let unit = c[1].trim_start_matches(|c: char| c.is_ascii_digit() || c == '.').trim();
    let long = if number(c[0]) { format!("{} {unit}", c[0]) } else { c[0].into() };
    let per = if has_word(t, &["minute"]) { "min" } else { "h" };
    Some((format!("{long} * {} * {} / ({} {}/{per}) in hours", c[1], c[2], c[3], if has_word(t, &["gallons"]) { "gallon" } else { "L" }), None))
}
/// "how many bricks for a wall 4m by 2.5m at 60 bricks per square metre"
fn bricks(t: &str) -> Option<Pair> {
    const THINGS: &str = "bricks|tiles|blocks|slates|stones";
    let c = fits(t, &format!("how many {THINGS} (do) (i) (need) for (a|the|my) wall|floor|roof|path (of) # by|x # at|with # ({THINGS}) per (a|one) square-metre|square-meter|m2|m²")).into_iter().next()?;
    let metres = |x: &str| x.trim_end_matches(|c: char| c.is_alphabetic() || c == ' ').to_string();
    let ends = |x: &str| x.ends_with('m') && !x.ends_with("mm") && !x.ends_with("cm") || x.ends_with("metres") || x.ends_with("meters");
    (ends(c[1]) && (ends(c[0]) || number(c[0])) && number(&metres(c[0])) && number(&metres(c[1]))).then(|| (format!("{} * {} * {}", metres(c[0]), metres(c[1]), c[2]), Some("Nothing is added for breakage, and nothing is taken off for doors and windows".into())))
}
/// "f/2.8 to f/5.6 how many stops": one stop is half or twice the light, and that goes with the square of the number.
fn stops(t: &str) -> Option<Pair> {
    let c = fits(t, "(how) (many) (f-stops) (stops) (from|between|is) * to|and * (how) (many) (stops|f-stops)").into_iter().next().filter(|_| t.contains("stops"))?;
    let v: Vec<&str> = c.iter().filter_map(|x| x.strip_prefix("f/").filter(|x| number(x))).collect();
    let [a, b] = v[..] else { return None };
    // The numbers on a lens are rounded: 2.8 stands for the square root of 8
    let k = 2.0 * (b.parse::<f64>().ok()? / a.parse::<f64>().ok()?).log2();
    let near = (k * 3.0).round() / 3.0;
    ((k - near).abs() < 0.06).then(|| (format!("Round[{}]/3", (near * 3.0).round()), Some("The numbers on a lens are rounded, so this is to the nearest third of a stop. Above 0 less light comes in, below 0 more".into())))
}
/// "scale 1:87 of 25 m"
fn model(t: &str) -> Option<Pair> {
    let c = fits(t, "(scale) (model) # (scale) (model) of|for #").into_iter().next()?;
    let n = c[0].strip_prefix("1:").filter(|n| n.parse::<u32>().is_ok_and(|n| n > 0))?;
    Some((format!("{} / {n} in cm", c[1]), Some(format!("The model is {n} times as small"))))
}
/// "president of france"
fn office(t: &str) -> Option<Pair> {
    let r = t.strip_prefix("the ").unwrap_or(t);
    let first = r.strip_prefix("current ").unwrap_or(r).split_once(" of ")?.0;
    ["president", "chancellor", "king", "queen", "prime minister", "monarch", "emperor", "head of state"].contains(&first).then(|| (format!("who is the {r}"), None))
}
/// "is ff0000 red"
fn tint(t: &str) -> Option<Pair> {
    let c = fits(t, "is * (a|the) (color|colour) *").into_iter().find(|c| c[1].chars().all(char::is_alphabetic))?;
    let code = c[0].trim_start_matches('#');
    (code.len() == 6 && code.bytes().all(|b| b.is_ascii_hexdigit())).then(|| (format!("color name of #{code}"), None))
}
/// "2300 hours in 12 hour format" and "8pm in 24 hour", where the hours are not to be added
fn clock(t: &str) -> Option<Pair> {
    if let Some(c) = fits(t, "(what) (is) (convert) # in|to|as (a) (the) 24 hour|hr (format|time|clock)").into_iter().find(|c| c[0].ends_with(['m', 'M'])) {
        return Some((format!("{} in 24 hour format", c[0]), None));
    }
    let c = fits(t, "(what) (is) (convert) # (hours|hrs|hour) (military) (time) in|to|on|as (a) (the) 12 hour|hr|hours (format|time|clock)").into_iter().chain(fits(t, "(what) (is) (convert) # (hours|hrs|hour) (military) (time) in|to|as am-pm|normal|regular|standard|civilian (time)")).next()?;
    let (h, m) = c[0].split_at_checked(2).filter(|_| c[0].len() == 4 && c[0].bytes().all(|b| b.is_ascii_digit()))?;
    Some((format!("{h}:{m} in 12 hour format"), None))
}
/// "hex ff + 1"
fn hexadecimal(t: &str) -> Option<Pair> {
    let r = t.strip_prefix("what is ").unwrap_or(t);
    let r = r.strip_prefix("hex ").or(r.strip_prefix("hexadecimal "))?.replace("0x", "");
    let w: Vec<&str> = r.split(' ').collect();
    let sum = w.len() > 2 && w.len() % 2 == 1 && w.iter().enumerate().all(|(k, x)| if k % 2 == 1 { matches!(*x, "+" | "-" | "*") } else { !x.is_empty() && x.bytes().all(|b| b.is_ascii_hexdigit()) });
    sum.then(|| (format!("{} in hex", w.iter().enumerate().map(|(k, x)| if k % 2 == 1 { x.to_string() } else { format!("0x{x}") }).collect::<Vec<_>>().join(" ")), Some("All the numbers were read as hexadecimal".into())))
}
/// "inverse of matrix 2 1 / 5 3"
fn rows(t: &str) -> Option<Pair> {
    let at = t.find(|c: char| c.is_ascii_digit() || c == '-').filter(|k| has_word(&t[..*k], &["matrix", "determinant", "inverse", "transpose", "rank", "trace", "eigenvalues"]))?;
    let (head, r) = (t[..at].replace("matrix ", ""), &t[at..]);
    let v: Vec<Vec<&str>> = r.split([';', '/', '|']).map(numbers).collect::<Option<_>>()?;
    let n = v[0].len();
    (v.len() > 1 && n > 1 && v.iter().all(|x| x.len() == n)).then(|| (format!("{head}{{{}}}", v.iter().map(|x| format!("{{{}}}", x.join(", "))).collect::<Vec<_>>().join(", ")), None))
}
/// "hours 1,2,3 passed 0,0,1" and "correlation between height 160,170,180 and weight 55,68,80": two lists with their names.
fn labelled(t: &str) -> Option<Pair> {
    let list = |x: &&str| x.contains(',') && numbers(x).is_some_and(|v| v.len() > 2);
    let w: Vec<&str> = t.split(' ').collect();
    let v: Vec<&str> = w.iter().copied().filter(list).collect();
    let [a, b] = v[..] else { return None };
    let names: Vec<&str> = w.iter().copied().filter(|x| !list(x)).collect();
    if a.split(',').count() != b.split(',').count() || names.iter().any(|x| x.contains(|c: char| !c.is_alphabetic())) {
        return None;
    }
    if let ["logistic", "regression", x, y] = names[..] {
        return Some((format!("logistic regression x {a} y {b}"), Some(format!("x is \"{x}\" and y is \"{y}\""))));
    }
    if names.first() == Some(&"correlation") || names.last() == Some(&"correlation") {
        return Some((format!("correlation {a} and {b}"), None));
    }
    let both = b.split(',').all(|x| matches!(x, "0" | "1")) && names.len() == 2;
    both.then(|| (format!("logistic regression x {a} y {b}"), Some(format!("Read as how the odds of \"{}\", which is y, change with \"{}\", which is x", names[1], names[0]))))
}
/// "16:9 width 1280 height"
fn ratio(t: &str) -> Option<Pair> {
    let ends = |c: &[&str], turned: bool| {
        let (a, b) = c[0].split_once(':').filter(|(a, b)| number(a) && number(b) && number(c[1]))?;
        Some((if turned { format!("{} * {a}/{b}", c[1]) } else { format!("{} * {b}/{a}", c[1]) }, Some(format!("The width is to the height as {a} to {b}"))))
    };
    let of = |p: &str| fits(t, p).into_iter().next();
    of("(aspect) (ratio) # (aspect) (ratio) (with) width (of) # (what|find) (is) (the) height").and_then(|c| ends(&c, false))
        .or_else(|| of("(aspect) (ratio) # (aspect) (ratio) (with) height (of) # (what|find) (is) (the) width").and_then(|c| ends(&c, true)))
}
/// "limit (1+1/n)^n": a limit in n that does not say where to
fn no_end(t: &str) -> Option<Pair> {
    let r = t.strip_prefix("what is the ").unwrap_or(t);
    let r = r.strip_prefix("limit of ").or(r.strip_prefix("limit ")).or(r.strip_prefix("lim "))?;
    let alone = letter(r)? == "n" && !r.contains("->") && !has_word(r, &["as", "to", "at"]);
    alone.then(|| (format!("limit {r} as n -> infinity"), Some("n was taken to grow without end".into())))
}
/// The clocks of one country that all change on the same day
fn clocks(t: &str) -> Option<Pair> {
    let place = ENDS.iter().find(|p| has_word(t, &p.0.split(' ').collect::<Vec<_>>()[..1]) && t.contains(p.0)).filter(|_| has_word(t, &["clocks", "daylight"]))?;
    let year = t.split(' ').find(|w| w.len() == 4 && w.bytes().all(|b| b.is_ascii_digit())).map_or(String::new(), |y| format!(" in {y}"));
    Some((format!("when do the clocks change in {}{year}", place.1), Some(DAY.into())))
}
/// The one letter of a formula that stands for a number
fn letter(t: &str) -> Option<&str> {
    let w: Vec<&str> = t.split(|c: char| !c.is_alphabetic()).filter(|w| !w.is_empty()).collect();
    let one = *w.iter().find(|w| w.len() == 1 && !matches!(**w, "e" | "i"))?;
    w.iter().all(|x| *x == one || matches!(*x, "e" | "pi" | "sin" | "cos" | "exp" | "log" | "ln" | "sqrt")).then_some(one)
}

/// "laplace transform of t e^-2t": what stands in an exponent without a space was meant to be up there, and the page says so
fn power(t: &str) -> Option<Pair> {
    let k = t.find("e^").filter(|k| !t[..*k].ends_with(char::is_alphanumeric))? + 2;
    let end = t[k..].find([' ', ')', ',', '+', '*', '/']).map_or(t.len(), |e| k + e);
    let x = &t[k..end];
    let bare = x.trim_start_matches('-');
    let cut = bare.find(|c: char| c.is_alphabetic())?;
    (number(&bare[..cut]) && bare.len() == cut + 1).then(|| (format!("{}({x}){}", &t[..k], &t[end..]), Some(format!("e^{x} was read as e^({x})"))))
}
/// "fibonacci numbers up to 100"
fn fibonacci(t: &str) -> Option<Pair> {
    let c = |p: &str| fits(t, &format!("(what) (are) (the) (list) (all) (of) (the) fibonacci numbers|sequence {p} #")).first().map(|c| c[0].to_string()).filter(|n| n.len() < 60 && n.bytes().all(|b| b.is_ascii_digit()));
    let (sign, n) = c("up-to|until|through").map(|n| ("<=", n)).or_else(|| c("below|under|less-than|smaller-than|before").map(|n| ("<", n)))?;
    Some((format!("Select[Table[Fibonacci[n], {{n, 1, 300}}], # {sign} {n} &]"), Some("Counted from 1, 1. Some begin with a 0 in front".into())))
}
/// "make a graph with nodes a b c and edges ab bc"
fn wired(t: &str) -> Option<Pair> {
    let c = fits(t, "(make|draw|plot|show) (me) (a) graph with (the) nodes|vertices * (and) (with) (the) edges *").into_iter().next()?;
    let nodes: Vec<&str> = c[0].split([' ', ',']).filter(|x| !x.is_empty() && *x != "and").collect();
    let edges: Vec<String> = c[1].split([' ', ',']).filter(|x| !x.is_empty() && *x != "and").map(|e| nodes.iter().find_map(|n| e.strip_prefix(n).map(|r| (n, r.trim_start_matches('-'))).filter(|(_, r)| nodes.contains(r))).map(|(a, b)| format!("{a}-{b}"))).collect::<Option<_>>()?;
    // A node without an edge would be missing from the picture
    nodes.iter().all(|n| edges.iter().any(|e| e.split('-').any(|x| x == *n))).then(|| (format!("graph with edges {}", edges.join(", ")), None))
}
/// "determinant of 3x3 matrix 1 2 3 4 5 6 7 8 10"
fn filled(t: &str) -> Option<Pair> {
    let c = fits(t, "* (of) (a|the) # matrix *").into_iter().next()?;
    let (n, m) = c[1].split_once('x').and_then(|(n, m)| Some((n.parse::<usize>().ok()?, m.parse::<usize>().ok()?))).filter(|(n, m)| (1..13).contains(n) && (1..13).contains(m))?;
    let v = numbers(c[2]).filter(|v| v.len() == n * m)?;
    let head = c[0].trim_end_matches(" of the").trim_end_matches(" of a").trim_end_matches(" of");
    Some((format!("{head} of {{{}}}", v.chunks(m).map(|r| format!("{{{}}}", r.join(", "))).collect::<Vec<_>>().join(", ")), Some("The numbers were read row by row".into())))
}
/// "entropy of water at 30 bar and 300 K": the tables of steam are asked in degrees Celsius
fn steam(t: &str) -> Option<Pair> {
    let c = fits(t, "* of|for water|steam at # and|, # k|kelvin").into_iter().next()?;
    let k = quod_num::Rat::parse(c[2]).filter(|k| *k > quod_num::Rat::parse("273.15").unwrap_or(quod_num::Rat::from(274)))? - quod_num::Rat::parse("273.15")?;
    let what = if has_word(t, &["steam"]) { "steam" } else { "water" };
    Some((format!("{} of {what} at {} and {} °C", c[0], c[1], crate::numbers::plain(&k)), Some(format!("{} K is {} °C", c[2], crate::numbers::plain(&k)))))
}
/// "parallel resistance of 100 220 and 470 ohm"
fn side_by_side(t: &str) -> Option<Pair> {
    let way = ["parallel", "series"].into_iter().find(|w| has_word(t, &[w]))?;
    let c = fits(t, "(what) (is) (the) (total|equivalent) parallel|series (total|equivalent) resistance|resistors (of|for) * ohm|ohms|Ω").into_iter().chain(fits(t, "(what) (is) (the) (total|equivalent) resistance (of|for) * ohm|ohms|Ω in (parallel|series)")).next()?;
    let v: Vec<&str> = c[0].split([' ', ',']).filter(|x| !x.is_empty() && *x != "and").collect();
    (v.len() > 1 && v.iter().all(|x| number(x))).then(|| (format!("{} ohm in {way}", v.join(" ohm, ")), None))
}
/// "is (p -> q) equivalent to (not p or q)"
fn logic(t: &str) -> Option<Pair> {
    let c = fits(t, "is|are * (logically) equivalent|equal to|with *").into_iter().chain(fits(t, "is|are * (logically) the same as *")).next()?;
    let own = |x: &str| x.split(|c: char| !c.is_alphanumeric()).filter(|w| !w.is_empty()).all(|w| w.len() == 1 || matches!(w, "and" | "or" | "not" | "xor" | "implies" | "iff" | "true" | "false"));
    let sign = |x: &str| x.contains("->") || x.contains("&&") || x.contains("||") || has_word(x, &["and", "or", "not", "xor", "implies"]);
    let clean = |x: &str| x.replace("&&", " and ").replace("||", " or ").replace('!', " not ").replace("  ", " ");
    (c.iter().all(|x| own(x)) && c.iter().any(|x| sign(x))).then(|| (format!("is ({}) <-> ({}) a tautology", clean(c[0]), clean(c[1])), Some("Two statements are equivalent if each follows from the other in every case".into())))
}
/// "p value of the slope x 1,2,3,4 y 1,2,4,5": what belongs to a fitted line stands on the page of the model
fn fitted(t: &str) -> Option<Pair> {
    let of = ["residual standard error", "p value of the slope", "p-value of the slope", "slope significant", "standard error of the slope"].iter().find(|w| t.contains(*w))?;
    let list = |x: &&str| x.contains(',') && numbers(x).is_some_and(|v| v.len() > 2);
    let w: Vec<&str> = t.split(' ').filter(list).collect();
    let (x, y): (Vec<String>, Vec<String>) = if let [a, b] = w[..] {
        // "of y ... on x ..." names the outcome first
        let first = t[..t.find(a)?].trim_end().ends_with(" y");
        let v = [a, b].map(|l| l.split(',').map(str::to_string).collect::<Vec<_>>());
        let [a, b] = v;
        if first { (b, a) } else { (a, b) }
    } else {
        let p: Vec<(String, String)> = t.split('(').skip(1).map(|p| p.split(')').next().and_then(|p| p.split_once(',')).map(|(a, b)| (a.trim().to_string(), b.trim().to_string()))).collect::<Option<_>>()?;
        p.into_iter().unzip()
    };
    if x.len() < 3 || x.len() != y.len() || !x.iter().chain(&y).all(|n| number(n)) { return None }
    let table = || format!("x,y\n{}\n", x.iter().zip(&y).map(|(a, b)| format!("{a},{b}")).collect::<Vec<_>>().join("\n"));
    if of.starts_with('p') || of.starts_with("slope") { return Some((format!("{}how much does y rise per x", table()), Some("p is the chance of such a slope or a steeper one if there were none".into()))) }
    if of.starts_with("residual") {
        let v = |v: &[String]| v.iter().map(|n| quod_num::Rat::parse(n)).collect::<Option<Vec<_>>>();
        let (x, y, n) = (v(&x)?, v(&y)?, quod_num::Rat::from(x.len() as i64));
        let sum = |a: &[quod_num::Rat], b: &[quod_num::Rat]| a.iter().zip(b).fold(quod_num::Rat::from(0), |s, (a, b)| s + a * b);
        let one = vec![quod_num::Rat::from(1); x.len()];
        let part = |a: &[quod_num::Rat], b: &[quod_num::Rat]| sum(a, b) - sum(a, &one) * sum(b, &one) / n.clone();
        let (xx, xy, yy) = (part(&x, &x), part(&x, &y), part(&y, &y));
        if xx == quod_num::Rat::from(0) { return None }
        let rest = (yy - xy.clone() * xy / xx) / (n - quod_num::Rat::from(2));
        return Some((format!("Sqrt[{rest}]"), Some(format!("The squares of what the line of best fit leaves over, added and divided by {} points less 2, and the root of it", x.len()))));
    }
    let points = x.iter().zip(&y).map(|(a, b)| format!("({a}, {b})")).collect::<Vec<_>>().join(", ");
    of.starts_with("standard").then(|| (format!("standard error of the slope for {points}"), None))
}

/// "A recipe uses 250 g of flour for 12 cookies. How much flour for 30 cookies?"
fn scaled(t: &str) -> Option<Pair> {
    let same = |a: &str, b: &str| a.trim_end_matches('s').eq_ignore_ascii_case(b.trim_end_matches('s'));
    let t = t.replace(". ", " ");
    let c = fits(&t, "(a|the|my) recipe uses|needs|takes|calls-for|has # (of) * for|makes # * how much|many * (do|does|is|are) (i|we|you|it|there) (need|needed|use) for|makes|make # *").into_iter()
        .find(|c| number(c[2]) && number(c[5]) && same(c[1], c[4]) && same(c[3], c[6]) && c[0].split_once(' ').is_some_and(|(n, u)| number(n) && quod_area::unit::unit(u).is_some()))?;
    Some((format!("{} * {} / {}", c[0], c[5], c[2]), Some(format!("For {} {} instead of {}, everything in the same proportion", c[5], c[6], c[2]))))
}
/// "with R1 = 1k and Rf = 10k": the names say which is which, and R1 is no cell of a table here
fn parts_named(t: &str) -> Option<Pair> {
    let t = t.replace('=', " = ").split_whitespace().collect::<Vec<_>>().join(" ");
    let low = t.to_lowercase();
    let one = |p: &str, to: &dyn Fn(&[&str]) -> String| fits(&t, p).into_iter().find(|c| c.iter().rev().take(2).all(|x| x.split(' ').count() < 3)).map(|c| (to(&c), None));
    let amp = "(what) (is) (the) (voltage) gain of|for (an|a|the) inverting|non-inverting|noninverting";
    let kind = if low.contains("non-inverting") || low.contains("noninverting") { "non-inverting" } else { "inverting" };
    let said = |f: &str, g: &str| format!("gain of {}{kind} op amp with {f} and {g}", if kind == "inverting" { "an " } else { "a " });
    one(&format!("{amp} op|operational amp|amplifier (circuit|stage) with|where|if r1|rin|rg (=|is) # (and) rf|r2 (=|is) #"), &|c| said(c[1], c[0]))
        .or_else(|| one(&format!("{amp} op|operational amp|amplifier (circuit|stage) with|where|if rf|r2 (=|is) # (and) r1|rin|rg (=|is) #"), &|c| said(c[0], c[1])))
        .or_else(|| one("(cutoff|cut-off|corner) (frequency) (of|for) (an|a|the) rc low|high pass|pass-filter|filter with|where r = # (and) c = #", &|c| format!("cutoff frequency of a {} pass with {} and {}", if has_word(&low, &["high"]) { "high" } else { "low" }, c[0], c[1])))
        .or_else(|| {
            let c = fits(&t, "r1 = # (and|,) r2 = # (in) series|parallel (with|at|on|,|and) (a|the) (supply|battery|voltage) (of) #").into_iter().find(|c| c.iter().all(|x| x.split(' ').count() < 3))?;
            let ohm = |x: &str| if x.ends_with(|c: char| c.is_ascii_digit()) { format!("{x} ohm") } else { x.to_string() };
            Some((format!("{} and {} in {} at {}", ohm(c[0]), ohm(c[1]), if has_word(&low, &["series"]) { "series" } else { "parallel" }, c[2]), None))
        })
}
/// What a reader would answer, but not as it is meant, one sign for each: the first entry whose sign occurs is tried, and no other one
/// of this list. Where it reads nothing, `TAIL` is still asked. So a new entry stands above those whose sign its sentences have as well.
pub(crate) const EARLY: &[Early] = &[
    Early { name: "difference", sign: |t| t.contains("ifference between"), specimen: "difference between 1998 and 2026", read: |t| apart(t) },
    Early { name: "invertible", sign: |t| t.contains(" mod ") && t.contains("invertible"), specimen: "is 4 invertible mod 6", read: |t| fits(t, "is # (a) (unit|invertible) (invertible) mod|modulo #").into_iter().find(|c| c.iter().all(|x| number(x))).map(|c| (format!("are {} and {} coprime", c[0], c[1]), Some(format!("{} has an inverse modulo {} exactly if the two have no common divisor", c[0], c[1])))) },
    Early { name: "response", sign: |t| t.starts_with("step ->") || t.starts_with("ramp ->"), specimen: "step -> 1/(s+1) -> scope", read: |t| Some((format!("block diagram {t}"), Some("The course in time can be asked with \"simulate\" before it".into()))) },
    Early { name: "netlist", sign: |t| t.contains(";"), specimen: "V1 a b 9; R1 a b 3", read: |t| netlist(t) },
    // A limit with its value: what it is stands in the answer, and nobody has to solve the line
    Early { name: "limit with value", sign: |t| t.starts_with("lim") && t.contains(" = "), specimen: "lim x->0 sin(x)/x = 1", read: |t| t.rsplit_once(" = ").filter(|(a, b)| !a.contains('=') && b.len() < 20).map(|(a, b)| (a.to_string(), Some(format!("The limit is worked out here. If it is {b}, what was written is true")))) },
    Early { name: "mtbf", sign: |t| t.starts_with("mtbf "), specimen: "mtbf for 5 units running 1000 hours with 2 failures", read: |t| fits(t, "mtbf for|of # units|devices|machines running|each|for # hours with # failures|failure").first().and_then(|c| Some((format!("mtbf with {} failures in {} hours", c[2], c[0].parse::<u32>().ok()?.checked_mul(c[1].parse().ok()?)?), Some("All units together ran for that long".into())))) },
    Early { name: "rc circuit", sign: |t| t.starts_with("rc circuit "), specimen: "rc circuit 1k 1uF 5V", read: |t| fits(t, "rc circuit (with) # (ohm|ohms) (and) # #").into_iter().find(|c| c[1].to_lowercase().ends_with('f') && c[2].to_lowercase().ends_with('v')).map(|c| (format!("RC time constant {} {}", if c[0].ends_with('k') { c[0].replace('k', " kohm") } else { format!("{} ohm", c[0]) }, c[1]), Some(format!("After this time the capacitor has 63 % of the {}", c[2])))) },
    Early { name: "figure eight", sign: |t| t.contains("figure eight") || t.contains("figure 8"), specimen: "draw a figure eight curve", read: |t| fits(t, "(show|draw|plot|sketch) (me) (a|the) figure eight|8 (curve)").first().map(|_| ("draw a lemniscate".into(), Some("There are several curves in the form of an eight, and this is the lemniscate".into()))) },
    Early { name: "map scale", sign: |t| t.contains("map scale") || t.contains("scale of"), specimen: "map scale of 1:25000 and 6 cm on the map how many m", read: |t| fits(t, "(a|the) (map) scale of # and # on (the) (a) map how many m|metres|meters|km|kilometres|kilometers (is|are) (that|it)").into_iter().find(|c| c[0].starts_with("1:")).map(|c| (format!("{} * {} in {}", c[1], &c[0][2..], if t.contains("km") || t.contains("kilo") { "km" } else { "m" }), Some(format!("On the map everything is {} times smaller", &c[0][2..])))) },
    Early { name: "negative modulus", sign: |t| t.contains(" mod -"), specimen: "17 mod -5", read: |t| fits(t, "(what-is) # mod #").into_iter().find(|c| c.iter().all(|x| x.trim_start_matches('-').bytes().all(|b| b.is_ascii_digit())))
        .map(|c| (format!("Mod[{}, {}]", c[0], c[1]), Some("The result has the sign of the divisor here. Many books take the remainder from 0 on, whatever the sign".into()))) },
    // The method of drawing it says nothing about the numbers
    Early { name: "bar model", sign: |t| t.starts_with("Bar model: ") || t.starts_with("bar model: "), specimen: "bar model: 3/4 of 20", read: |t| Some((t[11..].into(), Some("Worked out in numbers, without the bars".into()))) },
    Early { name: "vaccine", sign: |t| t.contains("vaccine efficacy"), specimen: "vaccine efficacy 8 of 100 vs 162 of 200", read: |t| fits(t, "(the) vaccine efficacy (of) # of # against|vs|versus|and # of #").into_iter().find(|c| c.iter().all(|x| number(x))).map(|c| (format!("relative risk {} of {} and {} of {}", c[0], c[1], c[2], c[3]), Some("The efficacy is 1 minus the relative risk".into()))) },
    Early { name: "unit group", sign: |t| t.starts_with("unit group of Q("), specimen: "unit group of Q(sqrt(2))", read: |t| Some((t.replacen("unit group", "fundamental unit", 1), Some("The units of its whole numbers are the powers of the fundamental unit, with either sign".into()))) },
    Early { name: "discriminant", sign: |t| t.contains("discriminant of ") || t.contains("resultant of "), specimen: "discriminant of x^3 - 3x + 1", read: |t| algebra(t) },
    Early { name: "kepler", sign: |t| t.ends_with(" au") && t.contains("period"), specimen: "orbital period at 5 au", read: |t| fits(t, "(kepler's|keplers) (third) (law) (:|,) (orbital) period (of) (a) (planet) at|for|of # au").into_iter().find(|c| number(c[0])).map(|c| (format!("Quantity[N[({})^(3/2)], \"years\"]", c[0]), Some("On an orbit around the Sun with this half axis. In years and au Kepler's third law is t^2 = a^3".into()))) },
    Early { name: "principal axes", sign: |t| t.contains("principal axes"), specimen: "principal axes of x^2 + x*y + y^2 = 1", read: |t| fits(t, "(find) (the) principal axes (of|for) *").first().and_then(|c| axes(c[0])) },
    Early { name: "syllogism", sign: |t| t.to_lowercase().starts_with("all ") && t.contains(". "), specimen: "all men are mortal and Socrates is a man. is Socrates a mortal", read: |t| syllogism(t) },
    Early { name: "congruence", sign: |t| t.contains(" mod "), specimen: "x = 2 mod 3, x = 3 mod 5", read: |t| fits(t, "(is) # =|≡|== # mod #").into_iter().find(|c| c.iter().all(|x| number(x.trim_start_matches('-')))).map(|c| (format!("Mod[{} - ({}), {}] == 0", c[0], c[1], c[2]), Some(format!("Read as a congruence: is the difference of the two a multiple of {}?", c[2])))).or_else(|| remainders(t)) },
    Early { name: "area and volume", sign: |t| t.contains("m2") || t.contains("m3"), specimen: "5 l/min in m3/h", read: |t| powers(t) },
    // With a sign behind it the C is no letter of a formula
    Early { name: "warmth", sign: |t| t.contains("\u{b0}") || t.contains("degrees c"), specimen: "25 °C + 10 °C", read: |t| warmth(t) },
    // The curve that everybody means by its name, and not the word in the dictionary
    Early { name: "drawn", sign: |t| ["show", "draw", "plot", "graph", "sketch"].iter().any(|w| t.starts_with(w)), specimen: "show me a hyperbola", read: |t| drawn(t) },
    // In a circle is not on it
    Early { name: "inside", sign: |t| t.contains(") in the circle ") || t.contains(") in the ellipse ") || t.contains(") in a circle "), specimen: "(1,2) in the circle x^2 + y^2 = 9", read: |t| Some((t.replacen(") in ", ") inside ", 1), Some("Inside means nearer than the edge. A point on the edge is not counted".into()))) },
    Early { name: "percent increase", sign: |t| t.contains(" percent increase") || t.contains("% increase"), specimen: "80 to 100 percent increase", read: |t| fits(t, "(from) # to # percent|% increase").into_iter().find(|c| c.iter().all(|x| number(x.trim_end_matches('%')))).map(|c| (format!("percent change from {} to {}", c[0].trim_end_matches('%'), c[1].trim_end_matches('%')), Some("Read as the increase from the first number to the second, in percent of the first. If something is to grow by one of these per cents, name it, as in \"80 plus 40%\"".into()))) },
    Early { name: "gini", sign: |t| t.starts_with("gini index of "), specimen: "gini index of 3 cats and 5 dogs", read: |t| fits(t, "gini index of # * and # *").into_iter().find(|c| number(c[0]) && number(c[2])).map(|c| (format!("gini impurity of {} {} and {} {}", c[0], c[1], c[2], c[3]), Some("Two groups are named, so this is the Gini impurity of decision trees and not the coefficient of incomes".into()))) },
    Early { name: "moving average", sign: |t| t.starts_with("moving average ") || t.starts_with("rolling mean "), specimen: "moving average of 1, 2, 3, 4, 5", read: |t| fits(t, "moving|rolling average|mean (of|for) *").first().filter(|c| numbers(c[0]).is_some_and(|v| v.len() > 3)).map(|c| (format!("moving average of {} with window 3", c[0]), Some("No window was named, so 3 values were taken together each time. Another one is asked with \"with window 4\" at the end".into()))) },
    Early { name: "exact", sign: |t| (t.starts_with("sin") || t.starts_with("cos") || t.starts_with("tan") || t.starts_with("log(") || t.starts_with("ln(")) && (t.ends_with(" exact") || t.ends_with(" exactly") || t.ends_with(" principal value")), specimen: "sin 45 degrees exact", read: |t| Some((t.trim_end_matches(" exactly").trim_end_matches(" exact").trim_end_matches(" principal value").into(), None)) },
    Early { name: "sma", sign: |t| t.to_lowercase().starts_with("sma("), specimen: "SMA(2) of 4 8 6 10", read: |t| t[4..].split_once(')').filter(|(n, r)| number(n) && numbers(r.trim().trim_start_matches("of ")).is_some()).map(|(n, r)| (format!("moving average of {} with window {n}", r.trim().trim_start_matches("of ")), Some("SMA is the simple moving average".into()))) },
    Early { name: "split", sign: |t| t.starts_with("split "), specimen: "split 130 euros 60/40", read: |t| fits(t, "split # (in) (a|the) (ratio) #").into_iter().find(|c| c[1].split('/').count() == 2 && c[1].split('/').all(number)).map(|c| (format!("divide {} in the ratio {}", c[0], c[1].replace('/', ":")), None)) },
    Early { name: "root simplified", sign: |t| t.ends_with(" simplified"), specimen: "sqrt of 200 simplified", read: |t| fits(t, "(the) (square) root (of) # simplified").first().map(|c| (format!("simplify sqrt({})", c[0]), None)).or_else(|| fits(t, "sqrt (of) # simplified").first().map(|c| (format!("simplify sqrt({})", c[0]), None))) },
    Early { name: "squares and cubes", sign: |t| t.contains("square of ") || t.contains("cube of "), specimen: "the square of 13 minus the square of 12", read: |t| fits(t, "(what-is) (the) square|cube of # minus|plus|times (the) square|cube of #").into_iter().find(|c| c.iter().all(|x| number(x))).map(|c| {
        let w: Vec<&str> = t.split_whitespace().collect();
        let p: Vec<&str> = w.iter().filter_map(|w| match *w { "square" => Some("2"), "cube" => Some("3"), _ => None }).collect();
        let sign = if t.contains(" minus ") { "-" } else if t.contains(" plus ") { "+" } else { "*" };
        (format!("{}^{} {sign} {}^{}", c[0], p[0], c[1], p[1]), None)
    }) },
    Early { name: "how much bigger", sign: |t| t.starts_with("how much ") && t.contains(" than "), specimen: "how much bigger is 5/6 than 3/4", read: |t| fits(t, "how much bigger|larger|greater|more|higher is # than #").into_iter().find(|c| c.iter().all(|x| x.split('/').all(number))).map(|c| (format!("{} - {}", c[0], c[1]), Some("How much bigger is taken as the difference, not as how many times".into()))) },
    Early { name: "double and add", sign: |t| t.starts_with("double ") || t.starts_with("triple "), specimen: "double 17 and add 6", read: |t| fits(t, "double|triple # (,) and|then (then) add|subtract #").into_iter().find(|c| c.iter().all(|x| number(x))).map(|c| (format!("{}*{} {} {}", if t.starts_with('d') { 2 } else { 3 }, c[0], if t.contains(" add ") { "+" } else { "-" }, c[1]), None)) },
    Early { name: "tiles", sign: |t| t.contains("tiles"), specimen: "How many tiles of 20 cm by 20 cm do I need for a floor of 4 m by 3 m?", read: |t| tiled(t) },
    Early { name: "over", sign: |t| t.contains(" / ") && t.matches('/').count() == 2, specimen: "4 GB / 50 Mbit/s", read: |t| over(t) },
    Early { name: "equal fractions", sign: |t| t.contains("fractions"), specimen: "find equivalent fractions of 2/3", read: |t| fits(t, "(find|show|give|list) (me) (some) equal|equivalent fractions of|to|for #").first().map(|c| (format!("fractions equal to {} on a fraction wall", c[0]), None)) },
    Early { name: "by hand", sign: |t| t.contains("division") || t.contains("divide") || t.contains("schriftlich"), specimen: "long division 845/7", read: |t| by_hand(t) },
    Early { name: "two products", sign: |t| t.contains("(") && (t.contains("vector") || t.contains(" times (") || t.contains(") x (")), specimen: "(1,2,3) times (4,5,6)", read: |t| fits(t, "(vector|vectors) * times|x|by (vector) *").into_iter().find(|c| c.iter().all(|x| x.starts_with('(') && x.ends_with(')') && x.matches(',').count() == 2))
        .map(|c| { let v = |x: &str| x.replace('(', "{").replace(')', "}"); (format!("{{\"dot product\" -> Dot[{0}, {1}], \"cross product\" -> Cross[{0}, {1}]}}", v(c[0]), v(c[1])), Some("There are two products of vectors, and the question does not say which: the first is a number and the second a vector".into())) }) },
    Early { name: "endless sum", sign: |t| t.contains("sum of ") && t.contains(" from ") && t.contains(" inf"), specimen: "sum of 1/n^2 from 1 to infinity", read: |t| endless(t) },
    Early { name: "comes after", sign: |t| t.contains(" comes after "), specimen: "what comes after a trillion", read: |t| named(t) },
    // Of these numbers only the sum is known, and 4 and 50 are none of them
    Early { name: "mean of a sum", sign: |t| t.contains(" numbers ") && (t.contains("average of ") || t.contains("mean of ")), specimen: "what is the average of 4 numbers with sum 50", read: |t| fits(t, "(what) (is) (the) average|mean of # numbers (with|whose|that|which) (a) sum|total|add-up-to|sum-to (is|of|to) #").first().filter(|c| c.iter().all(|x| number(x))).map(|c| (format!("{}/{}", c[1], c[0]), Some("The mean is the sum divided by how many there are".into()))) },
    Early { name: "roman and binary", sign: |t| t.contains("roman numerals and "), specimen: "write 25 in roman numerals and binary", read: |t| fits(t, "(write|convert|show|what-is) # in|to|as roman numerals and (in) binary").first().filter(|c| c[0].len() < 5 && c[0].bytes().all(|b| b.is_ascii_digit())).map(|c| (format!("{{\"in roman numerals\" -> RomanNumeral[{0}], \"in binary\" -> IntegerString[{0}, 2]}}", c[0]), None)) },
    Early { name: "resistors", sign: |t| ["r1", "R1", "r=", "R=", "r =", "R =", "C1", "c1", "L1"].iter().any(|x| t.contains(x)), specimen: "R1=10 R2=20 R3=30 in series", read: |t| parts_named(t).or_else(|| side(t)) },
    // A dozen of them, each for so much
    Early { name: "dozen", sign: |t| t.contains(" dozen ") && t.ends_with(" each"), specimen: "what does 3 dozen eggs cost at 25 cents each", read: |t| fits(t, "(what) (how) (much) (does|do|is|are) # dozen * (cost) at|for # (cents|cent|euros|dollars|pounds) each").into_iter().find(|c| number(c[0]) && !has_word(c[1], &["and", "plus"])).map(|c| (format!("{}*12*{}", c[0], if t.contains(" cents each") || t.contains(" cent each") { format!("{}/100", c[2]) } else { c[2].trim_start_matches(['$', '€', '£']).into() }), Some(if t.contains(" cent") { format!("A dozen is 12, and 100 cents are one euro or one dollar: each costs {} of them", c[2]) } else { format!("A dozen is 12, and {} is the price of each", c[2]) }))) },
    Early { name: "was and is now", sign: |t| t.contains(" now "), specimen: "a jacket was 80 and is now 60 how many percent off is that", read: |t| fits(t, "(a|an|the|my) * was|cost|used-to-cost # (and|but) (it) (is|costs) (now) (costs|is) # (now) (how) many|much|what percent|percentage|% (off|discount|less|cheaper|reduction) (is|was) (that|it|the-discount|the-reduction)").into_iter().find(|c| number(c[1].trim_start_matches(['$', '€', '£'])) && number(c[2].trim_start_matches(['$', '€', '£'])) && c[0].split(' ').count() < 4)
        .map(|c| (format!("percent change from {} to {}", c[1].trim_start_matches(['$', '€', '£']), c[2].trim_start_matches(['$', '€', '£'])), None)) },
    Early { name: "recipe", sign: |t| t.contains("recipe"), specimen: "a recipe uses 250 g of flour for 12 cookies. how much flour for 30 cookies", read: |t| scaled(t) },
    // One banana weighs 118 g, and that is not how many there are in a kilogram
    Early { name: "how many weigh", sign: |t| t.contains("how many ") && (t.contains(" kg") || t.contains(" kilo") || t.contains(" pound") || t.contains(" lb")), specimen: "how many bananas in a kg", read: |t| fits(t, "how many * (are|go) (there) in|to|into|make (a|one|1) kg|kilo|kilogram|pound|lb").into_iter().find(|c| c[0].split(' ').count() < 3 && quod_area::unit::unit(c[0]).is_none() && !c[0].contains(" of"))
        .map(|c| (format!("how many {} weigh 1 {}", c[0].trim_end_matches(" are"), if t.contains(" pound") || t.contains(" lb") { "lb" } else { "kg" }), None)) },
    Early { name: "how far apart", sign: |t| t.starts_with("how far apart are ("), specimen: "how far apart are (1,2,3) and (4,6,3)", read: |t| fits(t, "how far apart are * and *").into_iter().find(|c| c.iter().all(|x| x.starts_with('(') && x.ends_with(')') && x.contains(','))).map(|c| (format!("distance between {} and {}", c[0], c[1]), None)) },
    Early { name: "join", sign: |t| t.starts_with("join "), specimen: "join a, b, c with dashes", read: |t| joined(t) },
    Early { name: "a graph", sign: |t| t.starts_with("a graph with "), specimen: "a graph with 5 nodes", read: |t| Some((t[2..].into(), None)) },
    // Foot and pound side by side are one unit, and N m is not a nanometre here
    Early { name: "torque", sign: |t| t.contains("ft lb") || t.contains("ft-lb") || t.contains("foot pound") || t.contains("ft lbf"), specimen: "torque 50 ft lb in nm", read: |t| fits(t, "(convert) (torque) (of) # ft-lb|ft-lbs|ft-lbf|foot-pound|foot-pounds|lb-ft in|to|as nm|n-m|newton-metres|newton-meters|newton-metre|newton-meter").into_iter()
        .find(|c| number(c[0])).map(|c| (format!("{} ft-lb to N m", c[0]), Some("Read as newton metres, not as nanometres".into()))) },
    Early { name: "simplify not", sign: |t| t.starts_with("simplify !"), specimen: "simplify !(p && q)", read: |t| Some((format!("simplify not {}", t[10..].replace("&&", "and").replace("||", "or").replace('!', "not ")), None)) },
    Early { name: "bits", sign: |t| t.contains("0x") || t.contains("0b") || t.contains(" & "), specimen: "0xff & 0x0f", read: |t| bits(t) },
    Early { name: "parts of a mixture", sign: |t| t.contains("% in "), specimen: "568 ml * 5% in ml", read: |t| parts(t) },
    Early { name: "slanted", sign: |t| t.contains("tan(") || t.contains("sin(") || t.contains("cos("), specimen: "50 m * tan(32 degrees)", read: |t| slanted(t) },
    // Litres were asked for, and the answer was the gallons for that way
    Early { name: "litres from mpg", sign: |t| t.contains("mpg") && t.contains(" 100 km") && t.contains("how many"), specimen: "my car gets 30 mpg how many litres per 100 km is that", read: |t| fits(t, "(my|a|the) (car) (does|gets|has|do) # mpg (,) how many litres|liters|l per 100 km (is|are|does) (that|it|this) (use|need)").first().map(|c| (format!("{} mpg in l/100km", c[0]), None)) },
    Early { name: "mpg", sign: |t| t.contains("mpg") || t.contains("miles per gallon"), specimen: "litres per 100 km for 30 mpg", read: |t| fits(t, "(how) (many) l|litres|liters per 100 (km|kilometres|kilometers) is|are|for (the) # mpg|miles-per-gallon").first().map(|c| (format!("{} mpg in l/100km", c[0]), None)) },
    // "Easter be in 2031" was taken for 2031 days after the next Easter
    Early { name: "weekday in year", sign: |t| t.starts_with("what day ") && t.contains(" in "), specimen: "what day will christmas be in 2031", read: |t| fits(t, "what day (of) (the) (week) will|does|did|is|was * (be) (fall|falls) (on) in #").into_iter()
        .find(|c| c[0] != "it" && number(&c[1]) && c[1].len() == 4).map(|c| (format!("what day is {} {}", c[0], c[1]), None)) },
    Early { name: "doubled", sign: |t| t.contains("x2 ") && t.ends_with("= 0"), specimen: "2x2 - 8 = 0", read: |t| doubled(t) },
    Early { name: "a prime between", sign: |t| t.contains("a prime "), specimen: "is there a prime between 114 and 126", read: |t| fits(t, "(is) there (is) (always) a prime (number) between # and #").first().map(|c| (format!("prime numbers between {} and {}", c[0], c[1]), Some("The answer lists them, and an empty list {} says that there is none".into()))) },
    Early { name: "clock", sign: |t| t.contains("2 h") || t.contains("4 h") || t.contains("military"), specimen: "2300 hours in 12 hour format", read: |t| clock(t) },
    Early { name: "share", sign: |t| t.contains("/") && t.contains(" of a"), specimen: "3/8 of a cup in tablespoons", read: |t| share(t) },
    Early { name: "bed", sign: |t| t.contains("how many ") || t.contains("how much "), specimen: "how many liters of soil for a bed 2m by 1m by 30cm", read: |t| bed(t) },
    // Ai alone is no product of A and i
    Early { name: "airy", sign: |t| t.starts_with("Ai(") || t.starts_with("Bi("), specimen: "Ai(0)", read: |t| t[3..].strip_suffix(')').filter(|x| number(x.trim_start_matches('-')) || *x == "x").map(|x| (format!("Airy{}[{x}]", &t[..2]), Some(format!("Read as the Airy function {}", &t[..2])))) },
    Early { name: "confidence interval", sign: |t| t.contains("confidence interval"), specimen: "confidence interval for 7 of 10", read: |t| share_of(t) },
];
/// Asked where no sign occurs, and where the entry with the sign read nothing.
pub(crate) const TAIL: &[Teller] = &[
    // A story whose every word and number is accounted for is that story, and asking all areas about each piece of it takes seconds
    Teller { name: "strict", specimen: "A bag has 3 red and 7 blue marbles. I take one without looking. What is the chance that it is red?", read: |t| if [". ", "? ", ", how ", ", what ", ", is it ", ", growth ", ", npv ", ", angle "].iter().any(|s| t.contains(s)) { crate::tales::strict(t).into() } else { Turn::No } },
    Teller { name: "same", specimen: "permutations of 5 things taken 3", read: |t| same(t).into() },
];
pub fn early(t: &str) -> Option<Said> {
    EARLY.iter().find(|e| (e.sign)(t)).and_then(|e| (e.read)(t).map(|s| Said::from(s).by("early", e.name))).or_else(|| first("tail", TAIL, t).said())
}
/// "discriminant of x^3 - 3x + 1", "resultant of x^2 - 2 and x^2 - 3 in x"
fn algebra(t: &str) -> Option<Pair> {
    let poly = |p: &str, x: &str| quod_expr::parse(p).ok().is_some_and(|e| { let v = e.variables(); v.iter().any(|s| s.as_sym().is_some_and(|s| s.name() == x)) && v.iter().all(|s| s.as_sym().is_some_and(|s| s.name().len() == 1)) });
    if let Some(c) = fits(t, "(what-is) (the) resultant of # and # in|by|with-respect-to|for *").into_iter().find(|c| c[2].len() == 1 && c[..2].iter().all(|p| poly(p, c[2]))) {
        return Some((format!("Resultant[{}, {}, {}]", c[0], c[1], c[2]), None));
    }
    // The one of a square has a page of its own
    let c = fits(t, "(what-is) (the) discriminant of #").into_iter().next()?;
    let v = quod_expr::parse(c[0]).ok()?.variables();
    let [x] = &v[..] else { return None };
    let x = x.as_sym()?.name();
    (["^3", "^4", "^5", "^6"].iter().any(|p| c[0].contains(p)) && !c[0].contains('=') && poly(c[0], x)).then(|| (format!("Discriminant[{}, {}]", c[0], x), None))
}
/// "x^2+xy+y^2=1": the directions are the eigenvectors of its matrix, and a half axis is 1 over the root of its eigenvalue
fn axes(t: &str) -> Option<Pair> {
    let (l, r) = t.trim().split_once('=')?;
    let l = quod_expr::parse(&l.replace("xy", "x*y")).ok()?;
    let r = quod_expr::parse(r).ok()?.as_rat().filter(|r| !r.is_zero() && !r.is_neg())?;
    let (mut a, mut b, mut c) = (Rat::from(0), Rat::from(0), Rat::from(0));
    let terms = if l.head_name() == Some("Plus") { l.args().to_vec() } else { vec![l] };
    for m in terms {
        let (k, rest) = match m.args_of("Times") { Some([k, v @ ..]) if k.is_number() => (k.as_rat()?, v.to_vec()), Some(v) => (Rat::from(1), v.to_vec()), None => (Rat::from(1), vec![m.clone()]) };
        let what = rest.iter().map(|e| e.to_string()).collect::<Vec<_>>().join("*");
        *match &*what { "x^2" => &mut a, "y^2" => &mut c, "x*y" | "y*x" => &mut b, _ => return None } = k;
    }
    let (a, b, c) = (a / r.clone(), b / (Rat::from(2) * r.clone()), c / r);
    Some((format!("eigenvectors of {{{{{a}, {b}}}, {{{b}, {c}}}}}"), Some("The eigenvectors of the matrix of the form are the directions of the axes. A half axis is 1/sqrt of its eigenvalue, where that is above 0".into())))
}
/// "all cats are animals and tom is a cat. is tom an animal": three sentences, however they are joined
fn syllogism(t: &str) -> Option<Pair> {
    let c = fits(t, "all|every * are|is * and * is a|an * is * a|an *").into_iter().find(|c| c.iter().all(|x| !x.contains(['.', ' ']) || x.split(' ').count() < 3 && !x.contains(". ")) && c[2] == c[4])?;
    Some((format!("all {} are {}. {} is a {}. is {} an {}?", c[0], c[1], c[2], c[3].trim_end_matches('.'), c[4], c[5]), None))
}
/// "confidence interval for 7 of 10" is about a share, and not about the numbers 7 and 10
fn share_of(t: &str) -> Option<Pair> {
    let p = ["(a|the) (95%) confidence interval (for|of) (a) (share|proportion) (of) # of|out-of #", "# of|out-of # confidence interval", "# of|out-of # (patients|people|users|customers|persons|children|women|men) (got|were|are|said|felt) (better|cured|yes|well|satisfied|happy) (a|the) confidence interval"];
    let c = p.iter().find_map(|p| fits(t, p).into_iter().find(|c| c.iter().all(|x| x.bytes().all(|b| b.is_ascii_digit()))))?;
    let (k, n): (u64, u64) = (c[0].parse().ok()?, c[1].parse().ok()?);
    (k <= n && n > 1).then(|| (format!("confidence interval for {k} out of {n}"), Some(format!("Read as {k} of {n} tries. For the mean of measured values write them as a list"))))
}
/// "solve x = 2 mod 3, x = 3 mod 5"
fn remainders(t: &str) -> Option<Pair> {
    let t = t.trim_start_matches("solve ").replace(" and ", ", ");
    let v: Vec<Vec<&str>> = t.split(',').map(|p| p.split_whitespace().collect()).collect();
    let good = |p: &Vec<&str>| p.len() == 5 && p[0] == v[0][0] && p[1] == "=" && p[3] == "mod" && [p[2], p[4]].iter().all(|x| x.bytes().all(|b| b.is_ascii_digit()));
    (v.len() > 1 && v.iter().all(good)).then(|| (format!("solve {}", t.replace('=', "\u{2261}")), None))
}
/// "How many tiles of 20 cm by 20 cm do I need for a floor of 4 m by 3 m?"
fn tiled(t: &str) -> Option<Pair> {
    // "30x30 cm" is two sides, and so is "30 x 30 cm"
    let w: Vec<String> = t.split(' ').flat_map(|w| match w.split_once(['x', '×']) { Some((a, b)) if number(a) && number(b.trim_end_matches(['?', '.'])) => vec![a.to_string(), "x".into(), b.to_string()], _ => vec![w.to_string()] }).collect();
    let t = &w.join(" ");
    let c = fits(t, "how many tiles (of) (size) # by|x # (do|are) (i|we|needed) (need) (for|to-cover) (a|the) (floor|room|wall|bathroom|kitchen) (of) # by|x #").into_iter().find(|c| c.iter().all(|x| x.split(' ').count() < 3 && x.starts_with(|c: char| c.is_ascii_digit())))?;
    let unit = |k: usize| c[k].split_once(' ').map(|x| x.1.trim());
    let full = |k: usize, l: usize| format!("{}{}", c[k], if unit(k).is_none() { unit(l).map_or(String::new(), |u| format!(" {u}")) } else { String::new() });
    Some((format!("how many tiles for {} x {} with {} x {} tiles", full(2, 3), c[3].trim_end_matches('?'), full(0, 1), c[1]), None))
}
/// "4 GB / 50 Mbit/s" is a time: the second unit belongs to its number
fn over(t: &str) -> Option<Pair> {
    let (a, b) = t.split_once(" / ")?;
    let ((m, u), (n, v)) = (a.split_once(' ')?, b.split_once(' ')?);
    let (v1, w) = v.split_once('/')?;
    if !number(m) || !number(n) || quod_area::unit::unit(u)?.dim != quod_area::unit::unit(v1)?.dim || quod_area::unit::unit(w)?.dim != quod_area::unit::made("s") { return None }
    Some((format!("{a} / ({b}) in {w}"), None))
}
/// "V1 a b 9; R1 a b 3": parts between two points each, and no product of letters
fn netlist(t: &str) -> Option<Pair> {
    let v: Vec<Vec<&str>> = t.split(';').map(|p| p.split_whitespace().collect::<Vec<_>>()).filter(|p| !p.is_empty()).collect();
    let part = |p: &Vec<&str>| p.len() == 4 && p[0].len() > 1 && p[0].starts_with(['V', 'I', 'R', 'C', 'L']) && p[0][1..].bytes().all(|b| b.is_ascii_digit()) && p[3].starts_with(|c: char| c.is_ascii_digit());
    if v.len() < 2 || !v.iter().all(part) { return None }
    let zero = v[0][2];
    let ground = v.iter().any(|p| p[1..3].iter().any(|n| matches!(*n, "0" | "gnd" | "GND" | "ground")));
    let name = |n: &str| if !ground && n == zero { "0".to_string() } else { n.to_string() };
    let parts: Vec<String> = v.iter().map(|p| format!("{} {} {} {}", p[0], name(p[1]), name(p[2]), p[3])).collect();
    Some((format!("solve the circuit {}", parts.join("; ")), (!ground).then(|| format!("The voltages are counted from the point {zero}"))))
}
/// "R1=10 R2=20 R3=30 in series": the names say only what kind of part it is
fn side(t: &str) -> Option<Pair> {
    let t = t.replace(" = ", "=").replace(',', " ");
    let (mut v, mut unit, mut way, mut kind) = (vec![], None, None, None);
    for w in t.split_whitespace() {
        let w = w.to_lowercase();
        if let Some((n, x)) = w.split_once('=').filter(|(n, _)| n.starts_with(['r', 'c', 'l']) && n.len() > 1 && n[1..].bytes().all(|b| b.is_ascii_digit())) {
            if kind.is_some_and(|k| k != n.as_bytes()[0]) { return None }
            kind = Some(n.as_bytes()[0]);
            v.push(x.to_string());
        } else {
            match &*w {
                "series" | "parallel" if way.is_none() => way = Some(w.clone()),
                "in" | "and" | "total" | "resistance" | "capacitance" | "what" | "is" | "the" | "of" | "resistors" | "capacitors" | "connected" => {}
                "ohm" | "ohms" | "kohm" | "uf" | "nf" | "pf" | "mh" | "h" | "\u{3c9}" if !v.is_empty() => { let u = match &*w { "ohms" | "\u{3c9}" => "ohm", "uf" => "uF", "nf" => "nF", "pf" => "pF", "mh" => "mH", "h" => "H", u => u }.to_string(); if unit.as_ref().is_some_and(|x| *x != u) { return None } unit = Some(u) }
                _ => return None,
            }
        }
    }
    let part = match kind? { b'r' => { unit.get_or_insert("ohm".into()); "resistors" } b'c' => "capacitors", _ => "inductors" };
    let (unit, way) = (unit.filter(|_| v.len() > 1 && v.iter().all(|x| number(x)))?, way?);
    Some((format!("{} {part} in {way}", v.iter().map(|x| format!("{x} {unit}")).collect::<Vec<_>>().join(", ")), None))
}
/// "5 l/min in m3/h": the 3 is a power, and only in a unit
fn powers(t: &str) -> Option<Pair> {
    let w: Vec<String> = t.split(' ').map(|x| if x.contains('/') { x.replace("m2", "m^2").replace("m3", "m^3") } else { x.into() }).collect();
    let new = w.join(" ");
    (new != t).then_some((new, None))
}
/// "25 °C - 10 °C": two temperatures have a difference, and no sum
fn warmth(t: &str) -> Option<Pair> {
    let w = t.replace("degrees celsius", "\u{b0}C").replace("degrees c ", "\u{b0}C ").replace("degrees fahrenheit", "\u{b0}F");
    let one = |x: &str| ["\u{b0}C", "\u{b0}c", "\u{b0}F", "\u{b0}f"].iter().find_map(|u| x.trim().strip_suffix(u)).map(str::trim).filter(|n| number(n.trim_start_matches('-'))).map(|n| (n.to_string(), if x.trim().ends_with(['c', 'C']) { "celsius" } else { "fahrenheit" }));
    if let Some((n, u)) = one(&w) { return Some((format!("{n} {u} in {}", if u == "celsius" { "fahrenheit" } else { "celsius" }), None)) }
    let (a, sign, b) = [" + ", " - ", " minus ", " plus "].iter().find_map(|s| w.split_once(s).map(|(a, b)| (a, *s, b)))?;
    let ((a, u), (b, v)) = (one(a)?, one(b)?);
    if u != v { return None }
    // The readers of units say why two temperatures cannot be added
    Some(if sign.contains(['-', 'm']) { (format!("{} K{}", crate::numbers::plain(&(crate::numbers::rational(&a)? - crate::numbers::rational(&b)?)), if u == "celsius" { "" } else { " * 5/9" }), Some(format!("A difference of temperatures: 1 kelvin is as much as 1 degree Celsius{}", if u == "celsius" { "" } else { ", and 1 degree Fahrenheit is 5/9 of it" }))) } else { (format!("{a} {u} + {b} {u}"), None) })
}
fn drawn(t: &str) -> Option<Pair> {
    let c = fits(t, "show|draw|plot|graph|sketch (me) (a|an|the) (picture|graph|plot|curve) (of) (a|an|the) *").into_iter().min_by_key(|c| c[0].len())?;
    let to = match c[0].trim_end_matches(" curve").trim_end_matches(" function").trim_end_matches(" graph") {
        "sine" | "sine wave" | "sinus" | "sin wave" => "sin(x)", "cosine" | "cosine wave" => "cos(x)", "tangent" => "tan(x)", "parabola" => "x^2", "cubic" | "cubic parabola" => "x^3", "hyperbola" => "1/x", "exponential" => "e^x", "logarithm" | "natural logarithm" => "ln(x)", "square root" => "sqrt(x)",
        "bell" | "normal distribution" | "gaussian" | "standard normal distribution" => "exp(-x^2/2)/sqrt(2 pi)", "absolute value" => "abs(x)", "sigmoid" | "logistic" => "1/(1+e^(-x))", _ => return None,
    };
    Some((format!("plot {to}"), Some(format!("The plainest curve of this name, y = {to}"))))
}
/// Wordings that one other wording answers, with what the page says about it.
pub(crate) const SAME: &[(&str, &str, &str)] = &[
    ("(how) (many) permutations of|for # (different) (things|objects|items|elements|letters|people) (,) taken|choosing|chosen (at) (a) (time) # (at) (a) (time)", "ordered choices of $2 from $1", ""),
    ("(how) (many) combinations of|for # (different) (things|objects|items|elements|letters|people) (,) taken|choosing|chosen (at) (a) (time) # (at) (a) (time)", "$1 choose $2", ""),
    ("multiply|foil (out) (*)", "expand $1", ""),
    ("(how) (many) # permutations of|from # (things|objects|items|elements|letters|people)", "ordered choices of $1 from $2", ""),
    ("(what) (are) (the) (all) common factors|divisors of|for # and|,|& #", "factors of GCD[$1, $2]", "The common factors are the factors of the greatest one"),
    ("(what) (is) (the) (average|mean) (of) # and # weighted|weighted-by|with-weights (by|with) # and #", "weighted average of $1, $2 with weights $3, $4", ""),
    ("(a|the|my) coin (is|was) flipped|tossed|thrown # times (and|,) (it) shows|lands|gives|came|had|has (up) (on) # heads|tails (,) (is) (it) (the|this|that) (coin) fair (or) (biased)", "$2 heads in $1 flips is the coin fair", ""),
    ("(a) * converted|scored|got|hit|won|passed|succeeded (in) # of|out-of # (,) (and|but) (b) * converted|scored|got|hit|won|passed|succeeded (in) # of|out-of # (,|.) (which|who) (one) (is|was|does|did) (better|best)", "$2 of $3 vs $5 of $6", "More is taken as better, and the question is whether the difference is more than chance"),
    ("(split|divide|put|sort) (a) (class) (of) # * into|in groups|teams|rows of #", "$1 divided by $3 with a remainder", "The whole number says how many are full, and the remainder who is left over"),
    ("(where) (do|does) (the) circle|line|parabola|ellipse|curve * and|with (the) circle|line|parabola|ellipse|curve * intersect|meet|cross|touch", "intersection of $1 and $2", ""),
    ("# db (+|plus) # db", "add $1 dB and $2 dB together", "Taken as two sounds at once. Two gains one behind the other simply add up in decibels"),
    ("(which) (one) (is) better (,|:) # of|out-of # or|vs|versus|against # of|out-of #", "$1 of $2 vs $3 of $4", "More is taken as better, and the question is whether the difference is more than chance"),
    ("order of * on a|the rubik's|rubiks|rubik cube", "order of $1 on a cube", ""),
    ("rotate * by # degrees around|about the * axis (,) (with) (a|as) quaternion", "rotate $1 by $2 degrees about the $3-axis", "A quaternion q turns v into q v q^-1, which is the same turn"),
    ("how much|many (eggs|things|pieces|items|rolls|roses|cookies) is|are|in # dozen (eggs|rolls|roses|cookies)", "$1 * 12", "A dozen is 12"),
    ("# (euros|euro|dollars|pounds|€|$) growing (by|at) # a|per|each|every year for # years", "$1 grows $2 a year for $3 years", ""),
    ("npr (of) # #", "ordered choices of $2 from $1", ""), ("ncr (of) # #", "$1 choose $2", ""),
    ("bayesian (update) (with) (a) prior (of) * # success|successes in|of|out-of #", "posterior for $2 of $3 with prior $1", ""),
];
fn same(t: &str) -> Option<Said> {
    let number = |x: &str| x.trim().trim_end_matches('%').parse::<f64>().is_ok();
    // The name of a button on every pocket calculator, and no product of letters
    if let Some((a, b)) = ["nPr(", "nCr("].iter().find_map(|f| t.strip_prefix(f)).and_then(|r| r.strip_suffix(')')).and_then(|r| r.split_once(',')).filter(|(a, b)| number(a) && number(b)) { return same(&format!("{} {} {}", &t[..3], a.trim(), b.trim())) }
    spelt(t).map(Said::from).or_else(|| listed(t))
}
fn spelt(t: &str) -> Option<Pair> {
    let number = |x: &str| x.trim().trim_end_matches('%').parse::<f64>().is_ok();
    // Z6 is written with a line below as well
    if let Some(w) = t.split(' ').find(|w| w.len() > 1 && w.len() < 7 && w.starts_with(['Z', 'z']) && w[1..].bytes().all(|b| b.is_ascii_digit())).filter(|_| t.split(' ').any(|w| matches!(w, "field" | "ring" | "group" | "domain"))) { return Some((t.replacen(w, &format!("Z_{}", &w[1..]), 1), None)) }
    // "xy=1, yz=1": two letters in a row that come again elsewhere are products, and no names
    let pairs: Vec<&str> = t.split(',').map(str::trim).filter_map(|e| e.split_once('=')).filter(|(a, b)| number(b) && a.trim().len() == 2 && a.trim().bytes().all(|c| c.is_ascii_lowercase())).map(|x| x.0.trim()).collect();
    if pairs.len() > 1 && pairs.len() == t.split(',').count() && pairs.iter().all(|p| pairs.iter().any(|q| p != q && p.chars().any(|c| q.contains(c)))) { return Some((format!("solve {t}"), Some("Two letters side by side are multiplied".into()))) }
    // "The sum of C(n, k) for k from 0 to n is 2^n" says something, and nothing is to be added up to C(n, k)
    if let Some((sum, is)) = t.strip_prefix("the sum of ").filter(|r| r.contains(" from ")).and_then(|r| r.split_once(" is ")).filter(|(_, b)| !b.contains(' ') && b.contains(|c: char| c.is_ascii_digit())) { return Some((format!("sum of {sum}"), Some(format!("Compare it with {is}, which was said to be the same")))) }
    // Units of today come before old ones of the same name
    if let Some(c) = fits(t, "how many * (are|is|equal|equals) (there) (in) # *").into_iter().find(|c| number(c[1]) && [c[0], c[2]].iter().all(|u| quod_area::unit::unit(u).is_some() || matches!(*u, "degrees" | "radians" | "degree" | "radian"))) { return Some((format!("{} {} in {}", c[1], c[2], c[0]), None)) }
    None
}
fn listed(t: &str) -> Option<Said> {
    let number = |x: &str| x.trim().trim_end_matches('%').parse::<f64>().is_ok();
    SAME.iter().find_map(|(p, to, note)| {
        let c = fits(t, p).into_iter().find(|c| { let mut places = p.split(' ').filter(|w| w.contains(['#', '*'])); c.iter().all(|x| places.next() != Some("#") || number(x)) && (*to != "expand $1" || c[0].contains('(') && !c[0].contains(',')) })?;
        // "5 permutations of 3" is said as well, and nobody chooses more than there are
        if p.contains("# permutations") {
            let (a, b): (u64, u64) = (c[0].parse().ok()?, c[1].parse().ok()?);
            return Some(Said::from(format!("ordered choices of {} from {}", a.min(b), a.max(b))).by("same", p));
        }
        if to.starts_with("factors of GCD") {
            let gcd = |mut a: u64, mut b: u64| { while b > 0 { (a, b) = (b, a % b) } a };
            return Some(Said::from((format!("factors of {}", gcd(c[0].parse().ok()?, c[1].parse().ok()?)), Some(note.to_string()))).by("same", p));
        }
        Some(Said::from((c.iter().enumerate().fold(to.to_string(), |q, (k, v)| q.replace(&format!("${}", k + 1), v)), (!note.is_empty()).then(|| note.to_string()))).by("same", p))
    })
}
/// "long division 845/7" and "845 : 7 schriftlich"
fn by_hand(t: &str) -> Option<Pair> {
    let german = t.contains("schriftlich");
    let c = ["(show|do) (the) (long) division (of|for) #", "(show|do) (the) (long) division (of|for) # :|/|÷|by|divided-by #", "# (by|with|as|using|in) long division", "# :|/|÷|by|divided-by # (by|with|as|using|in) long division", "# :|/|÷|by|divided-by # schriftlich (dividieren|teilen|dividiert)", "# schriftlich (dividieren|teilen|dividiert)", "divide # by # by|with|using long division", "schriftlich # :|/|÷|durch|by #", "schriftliche division (von) #", "schriftliche division (von) # :|/|÷|durch|by #"].iter().find_map(|p| fits(t, p).into_iter().next())?;
    let (a, b) = match c[..] { [a, b] => (a, b), [x] => x.split_once(['/', ':', '÷']).map(|(a, b)| (a.trim(), b.trim()))?, _ => return None };
    let ok = (t.contains("long") || german) && [a, b].iter().all(|x| !x.is_empty() && x.bytes().all(|b| b.is_ascii_digit()));
    ok.then(|| (if german { format!("german long division of {a} : {b}") } else { format!("long division {a} : {b}") }, None))
}
/// "0xff & 0x0f"
fn bits(t: &str) -> Option<Pair> {
    let w: Vec<&str> = t.split(' ').collect();
    let [a, sign, b] = w[..] else { return None };
    let f = match sign { "&" | "and" => "BitAnd", "|" | "or" => "BitOr", "^" | "xor" => "BitXor", _ => return None };
    let n = |x: &str| match x.split_at_checked(2)? { ("0x" | "0X", d) => u64::from_str_radix(d, 16).ok(), ("0b" | "0B", d) => u64::from_str_radix(d, 2).ok(), _ => x.parse().ok() };
    let (a, b) = (n(a)?, n(b)?);
    Some((format!("{f}[{a}, {b}]"), Some(format!("The bits of {a} and {b}, one by one"))))
}
/// "568 ml * 5% in ml"
fn parts(t: &str) -> Option<Pair> {
    let c = fits(t, "# *|x|times # in *").into_iter().find(|c| c.len() == 3 && c[1].ends_with('%') && !c[0].ends_with('%') && c[0].contains(' '))?;
    Some((format!("{} * {}/100 in {}", c[0], c[1].trim_end_matches('%'), c[2]), None))
}
/// "50 m * tan(32 degrees)": the sine of an angle is a number, and a length times a number is a length
fn slanted(t: &str) -> Option<Pair> {
    let open = ["sin(", "cos(", "tan("].iter().find_map(|f| t.find(f))?;
    let (head, r) = (&t[open..open + 3], &t[open + 4..]);
    let (angle, tail) = r.split_once(')')?;
    let deg = ["degrees", "degree", "deg", "°"].iter().find_map(|d| angle.trim().strip_suffix(d)).map(str::trim).filter(|a| number(a))?;
    let (rest, by) = match (t[..open].trim(), tail.trim()) {
        (l, "") => (l.strip_suffix('*').map(|l| (l.trim(), "*")).or_else(|| l.strip_suffix('/').map(|l| (l.trim(), "/"))))?,
        ("", r) => (r.strip_prefix('*')?.trim(), "*"),
        _ => return None,
    };
    let (n, u) = rest.split_once(' ').or_else(|| rest.find(|c: char| c.is_alphabetic()).map(|k| rest.split_at(k)))?;
    (number(n) && quod_area::unit::unit(u).is_some()).then(|| (format!("Quantity[N[{n}{by}{}[{deg} Degree]], \"{u}\"]", ["Sin", "Cos", "Tan"][["sin", "cos", "tan"].iter().position(|h| *h == head).unwrap_or(0)]), None))
}
/// "2x2 - 8 = 0" is an equation, though 2x2 alone is 2 times 2
fn doubled(t: &str) -> Option<Pair> {
    let r = t.strip_prefix("solve ").unwrap_or(t);
    let n = r.split_once("x2 ").filter(|(n, r)| number(n) && !r.contains("x2"))?.0;
    Some((format!("solve {}", r.replacen("x2", "x^2", 1)), Some(format!("{n}x2 was read as {n}x^2 and not as {n} times 2"))))
}
/// The difference between 1998 and 2026 is how far they are apart, and nobody expects it below zero.
fn apart(t: &str) -> Option<Pair> {
    let c = fits(t, "(what|whats|what's) (is) (the) difference between * and *").into_iter().find(|c| c.iter().all(|x| number(x)))?;
    (c[0].parse::<f64>().ok()? < c[1].parse::<f64>().ok()?).then(|| (format!("{} - ({})", c[1], c[0]), Some(format!("The smaller number was taken from the larger one. In the order they are named, {} - {}, the result is below zero", c[0], c[1]))))
}
fn endless(t: &str) -> Option<Pair> {
    let c = fits(t, "(what) (is) (the) (infinite) sum of * from # to infinity|inf|infinite").into_iter().find(|c| number(c[1]))?;
    Some((format!("sum of {} from {} = {} to infinity", c[0], letter(c[0])?, c[1]), None))
}
fn named(t: &str) -> Option<Pair> {
    const NAMES: [&str; 6] = ["thousand", "million", "billion", "trillion", "quadrillion", "quintillion"];
    let w = t.rsplit(' ').next()?;
    let k = NAMES[..5].iter().position(|n| *n == w)?;
    fits(t, "what|which (number) comes after (a|one) *").first()?;
    Some((format!("1{} + 1", "000".repeat(k + 1)), Some(format!("The next number with a name of its own is a {}, which is a thousand {w}", NAMES[k + 1]))))
}
/// "3/8 of a cup in tablespoons"
fn share(t: &str) -> Option<Pair> {
    let c = fits(t, "(what) (is) (convert) (how) (many|much) (is) # of (a|an) * in|to *").into_iter().find(|c| c[0].contains('/') && quod_area::unit::unit(c[1]).is_some())?;
    Some((format!("{} {} in {}", c[0], c[1], c[2]), None))
}
/// "how many liters of soil for a bed 2m by 1m by 30cm"
fn bed(t: &str) -> Option<Pair> {
    let c = fits(t, "how many|much * of soil|earth|compost|water|sand|mulch|concrete|gravel (do) (i|we) (need) for|in|to (fill) (a|an|the|my) (raised) * # by|x # by|x # (deep|high|thick)").into_iter().find(|c| c[1].split(' ').count() < 3 && quod_area::unit::unit(c[0]).is_some())?;
    Some((format!("volume of a box {} by {} by {} in {}", c[2], c[3], c[4], c[0]), None))
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn a_last_time() {
        for (q, a) in [
            ("17 modulo 5", "17 mod 5"), ("height 150,160,170 weight 50,60,65 correlation", "correlation 150,160,170 and 50,60,65"), ("logistic growth K 1000 P0 10 r 0.5 t 10", "logistic growth from 10 capacity 1000 rate 0.5 after 10"),
            ("A bacteria culture grew from 100 to 800 in 6 hours. What is the doubling time?", "doubling time from 100 to 800 in 6 hours"), ("cooling coffee from 90 to 60 degrees in 10 minutes in a room of 20, when is it 40?", "coffee cools from 90 to 60 in 10 minutes in a room of 20 when is it 40"),
            ("lever 100 N at 2 m, load at 0.5 m", "100 N * 2 m / (0.5 m)"), ("a quarter of a million", "1/4 of 1000000"), ("1.5 million / 3", "1500000 / 3"), ("perfect numbers below 1000", "Select[Range[1000 - 1], PerfectNumberQ]"), ("what is mcmxcix", "what is MCMXCIX"), ("what quarter is august in", "Ceiling[8/3]"),
            ("quadradic x2+3x-4=0", "solve x^2+3x-4=0"), ("hex ff + 1", "0xff + 0x1 in hex"), ("inverse of matrix 2 1 / 5 3", "inverse of {{2, 1}, {5, 3}}"), ("is (1,2) inside the circle x^2 + y^2 = 9", "(1)^2 + (2)^2 < 9"), ("join a, b, c with dashes", "StringRiffle[{\"a\", \"b\", \"c\"}, \"-\"]"), ("split \"a,b,c\" at the comma", "StringSplit[\"a,b,c\", \",\"]"), ("scale 1:87 of 25 m", "25 m / 87 in cm"), ("king of spain", "who is the king of spain"), ("is 00ff00 green", "color name of #00ff00"),
            ("hours 1,2,3 passed 0,0,1", "logistic regression x 1,2,3 y 0,0,1"), ("16:9 width 1280 height", "1280 * 9/16"), ("limit (1+1/n)^n", "limit (1+1/n)^n as n -> infinity"),
            ("when do the clocks change in the uk in 2027", "when do the clocks change in london in 2027"), ("is gold a metal", "does the dictionary put gold under metal"), ("convert the markdown \"# Title\" to html", "markdown to html: # Title"),
            ("difference between a square and a rectangle", "difference between the words square and rectangle"), ("tax on 50000 in the uk", "income tax on 50000 in uk"),
        ] {
            assert!(late(q).iter().any(|x| x.text == a), "{q}: {:?}", late(q));
        }
        for (q, a) in [
            ("permutations of 5 things taken 3", "ordered choices of 3 from 5"), ("nPr(5, 3)", "ordered choices of 3 from 5"), ("how many grams in 3 ounces", "3 ounces in grams"), ("how many radians is 120 degrees", "120 degrees in radians"), ("multiply (x+2)(x-3)", "expand (x+2)(x-3)"),
            ("common factors of 24 and 36", "factors of 12"), ("is Z6 a field", "is Z_6 a field"), ("xy=1, yz=1, xz=1", "solve xy=1, yz=1, xz=1"), ("split 23 pupils into groups of 4", "23 divided by 4 with a remainder"), ("10 dB + 10 dB", "add 10 dB and 10 dB together"), ("3 permutations of 5", "ordered choices of 3 from 5"), ("average of 80 and 90 weighted 2 and 3", "weighted average of 80, 90 with weights 2, 3"), ("coin is flipped 10 times and shows 9 heads is it fair", "9 heads in 10 flips is the coin fair"),
            ("845 : 7 schriftlich", "german long division of 845 : 7"), ("long division 845/7", "long division 845 : 7"), ("V1 a b 9; R1 a b 3", "solve the circuit V1 a 0 9; R1 a 0 3"), ("V1 in 0 9; R1 in 0 3", "solve the circuit V1 in 0 9; R1 in 0 3"),
            ("is 4 invertible mod 6", "are 4 and 6 coprime"), ("lim x->0 sin(x)/x = 1", "lim x->0 sin(x)/x"), ("mtbf for 5 units running 1000 hours with 2 failures", "mtbf with 2 failures in 5000 hours"), ("rc circuit 1k 1uF 5V", "RC time constant 1 kohm 1uF"),
            ("draw a figure eight curve", "draw a lemniscate"), ("map scale of 1:25000 and 6 cm on the map how many m", "6 cm * 25000 in m"), ("R1=10 R2=20 R3=30 in series", "10 ohm, 20 ohm, 30 ohm resistors in series"), ("C1 = 4 uF, C2 = 12 uF in series", "4 uF, 12 uF capacitors in series"),
            ("Ai(0)", "AiryAi[0]"), ("double 17 and add 6", "2*17 + 6"), ("the square of 13 minus the square of 12", "13^2 - 12^2"), ("how much bigger is 5/6 than 3/4", "5/6 - 3/4"), ("4 GB / 50 Mbit/s", "4 GB / (50 Mbit/s) in s"), ("300 m / 20 m/s", "300 m / (20 m/s) in s"), ("How many tiles of 20 cm by 20 cm do I need for a floor of 4 m by 3 m?", "how many tiles for 4 m x 3 m with 20 cm x 20 cm tiles"), ("sin 45 degrees exact", "sin 45 degrees"), ("SMA(2) of 4 8 6 10", "moving average of 4 8 6 10 with window 2"), ("split 130 euros 60/40", "divide 130 euros in the ratio 60:40"), ("confidence interval for 7 of 10", "confidence interval for 7 out of 10"), ("solve x = 2 mod 3, x = 3 mod 5", "solve x \u{2261} 2 mod 3, x \u{2261} 3 mod 5"), ("A bag has 3 red and 7 blue marbles. I take one without looking. What is the chance that it is red?", "Binomial[3, 1]/Binomial[10, 1]"), ("show me a hyperbola", "plot 1/x"), ("draw a sine curve", "plot sin(x)"), ("sqrt of 200 simplified", "simplify sqrt(200)"),
        ] {
            assert_eq!(early(q).map(|x| x.text).unwrap_or_default(), a, "{q}");
        }
    }
    /// A name x2 beside x1, a word that is no number, a list without its partner
    #[test]
    fn not_these() {
        for q in ["x1 + x2 = 3, x = 1", "what is civic", "hex 12 34", "hours 1,2,3 passed 0,0", "is 7 a prime", "is my cat a dog", "limit sin(x)/x", "what will new year be in 2028", "1,2,3 4,5,6"] {
            assert!(late(q).is_empty(), "{q}: {:?}", late(q));
        }
        for q in ["difference between 9 and 5", "difference between a and b", "how many people live in a house 2 by 3 by 4", "what comes after a", "9999 apples in 12 hour format", "8pm plus 24 hours", "2 h in minutes", "2x2 - 4 = 1", "how many grams in a kg", "a recipe uses 250 g of flour for 12 cookies. how much sugar for 30 cookies", "3 dozen eggs at 2.50 a dozen"] {
            assert_eq!(early(q), None, "{q}");
        }
    }
    #[test]
    fn meant_and_not_read_so() {
        for (q, a) in [
            ("difference between 1998 and 2026", "2026 - (1998)"), ("sum of 1/n^2 from 1 to infinity", "sum of 1/n^2 from n = 1 to infinity"), ("what comes after a trillion", "1000000000000 + 1"), ("2300 hours in 12 hour format", "23:00 in 12 hour format"), ("what is 8pm in 24 hour", "8pm in 24 hour format"), ("2x2 - 8 = 0", "solve 2x^2 - 8 = 0"), ("join red, green with commas", "StringRiffle[{\"red\", \"green\"}, \",\"]"), ("3/8 of a cup in tablespoons", "3/8 cup in tablespoons"),
            ("gain of an inverting op amp with r1 = 1k and rf = 10k", "gain of an inverting op amp with 10k and 1k"), ("gain of a non-inverting op amp with rf=10k, r1=1k", "gain of a non-inverting op amp with 10k and 1k"),
            ("gain of an inverting op amp with R1 = 1k and Rf = 10k", "gain of an inverting op amp with 10k and 1k"), ("cutoff frequency of an rc low pass with r=1k and c=100nf", "cutoff frequency of a low pass with 1k and 100nf"), ("r1=4 r2=6 series 20v", "4 ohm and 6 ohm in series at 20v"), ("what does 3 dozen eggs cost at 25 cents each", "3*12*25/100"), ("a jacket was 80 and is now 60 how many percent off is that", "percent change from 80 to 60"), ("a tv was 400 and now costs 300 what percent discount is that", "percent change from 400 to 300"), ("how many bananas in a kg", "how many bananas weigh 1 kg"), ("a recipe uses 250 g of flour for 12 cookies. how much flour for 30 cookies", "250 g * 30 / 12"),
            ("how far apart are (1,2,3) and (4,6,3)", "distance between (1,2,3) and (4,6,3)"),
            ("how many liters of soil for a bed 2m by 1m by 30cm", "volume of a box 2m by 1m by 30cm in liters"),
        ] {
            assert_eq!(early(q).map(|x| x.text).as_deref(), Some(a), "{q}");
        }
    }
}
