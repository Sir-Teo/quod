//! Whole questions in plain English against truths computed outside this crate with Python's
//! fractions, datetime, itertools (counting every case) and mpmath (40 digits).
//! R exact number, E real number, D date, K clock (seconds, days later), S seconds, W words, I interval.
use quod_life::{ask, Date, Status, Value};
use quod_num::Rat;

fn today() -> Option<Date> {
    Date::new(2026, 12, 23).ok()
}
const TRUTHS: &[(&str, char, &str)] = &[
    ("probability of 3 heads in 5 flips", 'R', "5/16"),
    ("what is the probability of getting 3 heads in 5 coin flips?", 'R', "5/16"),
    ("chance of exactly 3 heads when flipping a coin 5 times", 'R', "5/16"),
    ("probability of at least 3 heads in 5 flips", 'R', "1/2"),
    ("probability of getting at least 2 heads in 4 coin tosses", 'R', "11/16"),
    ("chance of no heads in 3 flips", 'R', "1/8"),
    ("flip a coin 10 times, probability of exactly 5 heads", 'R', "63/256"),
    ("probability of at most 2 tails in 6 tosses", 'R', "11/32"),
    ("probability of more than 7 heads in 10 flips", 'R', "7/128"),
    ("probability of fewer than 3 heads in 10 flips", 'R', "7/128"),
    ("probability of between 4 and 6 heads in 10 flips", 'R', "21/32"),
    ("probability of 5 heads in a row", 'R', "1/32"),
    ("probability of 3 heads in a row in 10 flips", 'R', "65/128"),
    ("chance of a streak of 4 tails in 12 coin flips", 'R', "153/512"),
    ("expected number of flips to get 3 heads in a row", 'R', "14"),
    ("probability of all heads in 4 flips", 'R', "1/16"),
    ("probability of heads", 'R', "1/2"),
    ("probability of heads 0.6, probability of 3 heads in 5 flips", 'R', "216/625"),
    ("probability of getting a head in 3 flips", 'R', "7/8"),
    ("probability of 3 heads and 2 tails", 'R', "5/16"),
    ("probability of 3 heads and then 2 tails", 'R', "1/32"),
    ("odds of flipping heads twice", 'R', "1/4"),
    ("probability of rolling a 7 with two dice", 'R', "1/6"),
    ("what are the chances of rolling a 7 with 2 dice?", 'R', "1/6"),
    ("probability that the sum of two dice is 9", 'R', "1/9"),
    ("probability of rolling a 6", 'R', "1/6"),
    ("probability of rolling a 6 in 4 rolls", 'R', "671/1296"),
    ("probability of sum of 3 dice at least 15", 'R', "5/54"),
    ("probability of rolling at least 4 on a d20", 'R', "17/20"),
    ("probability of 2 sixes in 5 rolls", 'R', "625/3888"),
    ("probability of rolling doubles", 'R', "1/6"),
    ("probability of a yahtzee", 'R', "1/1296"),
    ("average of 3d6", 'R', "21/2"),
    ("3d6 total 10", 'R', "1/8"),
    ("chance of rolling 2d6 over 9", 'R', "1/6"),
    ("probability of rolling an even number", 'R', "1/2"),
    ("probability of rolling a 1 or a 6", 'R', "1/3"),
    ("probability of rolling a 7 or 11 with two dice", 'R', "2/9"),
    ("probability of rolling an 8 on a 6 sided die", 'R', "0"),
    ("probability of no sixes in 3 rolls", 'R', "125/216"),
    ("expected number of rolls to get a 6", 'R', "6"),
    ("probability of snake eyes", 'R', "1/36"),
    ("probability of rolling a prime number with one die", 'R', "1/2"),
    ("probability of drawing an ace", 'R', "1/13"),
    ("chance of drawing a king or a heart from a deck", 'R', "4/13"),
    ("probability of 2 aces in 5 cards", 'R', "2162/54145"),
    ("probability of at least one ace in 5 cards", 'R', "18472/54145"),
    ("probability of drawing two aces in a row", 'R', "1/221"),
    ("probability of drawing 2 kings with replacement", 'R', "1/169"),
    ("probability of drawing the ace of spades", 'R', "1/52"),
    ("probability of drawing a red card", 'R', "1/2"),
    ("probability of drawing a face card", 'R', "3/13"),
    ("probability of a full house", 'R', "6/4165"),
    ("odds of a royal flush", 'R', "1/649740"),
    ("probability of two pair in a 5 card hand", 'R', "198/4165"),
    ("probability of 5 hearts in 5 cards", 'R', "33/66640"),
    ("probability that two people share a birthday in a room of 23", 'R', "38093904702297390785243708291056390518886454060947061/75091883268515350125426207425223147563269805908203125"),
    ("birthday problem 30 people", 'R', "9155292769247515688463664204581601330417463671119878183963440529188469/12962030625262519859085092767427552277425499342208403503894805908203125"),
    ("chance that 2 people in a class of 25 share the same birthday", 'R', "5689337892098486666289143070200558294086544632989664632317/10004116148447957520459906484225353834116619892120361328125"),
    ("how many people for a 50% chance of a shared birthday", 'R', "23"),
    ("bag with 5 red and 3 blue marbles, draw 2, probability both are red", 'R', "5/14"),
    ("bag has 5 red and 3 blue marbles, draw 2 with replacement, probability both red", 'R', "25/64"),
    ("an urn contains 4 white and 6 black balls. 3 balls are drawn. probability of exactly 2 white", 'R', "3/10"),
    ("5 red and 3 blue marbles, probability of drawing a red marble", 'R', "5/8"),
    ("box of 20 bulbs, 4 defective, pick 3, probability of no defective", 'R', "28/57"),
    ("socks 6 black 4 white in a drawer pick 2 probability matching", 'R', "7/15"),
    ("1% drop rate, chance of at least one drop in 100 tries", 'R', "63396765872677049506938397342748261381028792336107630859404262730068295524927525181280345648997304959933843089934715672528176430319820058414289464550829242572610964993901729162885021780083239150509999/100000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000"),
    ("probability of at least one success in 10 trials with 5% chance", 'R', "4108933742199/10240000000000"),
    ("test 99% accurate prevalence 1% probability of disease given positive", 'R', "1/2"),
    ("bayes prevalence 2% sensitivity 90% specificity 95%", 'R', "18/67"),
    ("odds of 3 to 1 as a probability", 'R', "3/4"),
    ("odds of 5 to 2 against as a probability", 'R', "2/7"),
    ("lottery 6 from 49", 'R', "1/13983816"),
    ("5 choose 2", 'R', "10"),
    ("10P3", 'R', "720"),
    ("10C3", 'R', "120"),
    ("52 choose 5", 'R', "2598960"),
    ("how many ways to choose 3 from 10", 'R', "120"),
    ("how many ways can you choose 4 people from a group of 12?", 'R', "495"),
    ("how many ways can you arrange 5 books", 'R', "120"),
    ("in how many ways can 5 people sit in a row", 'R', "120"),
    ("how many ways to arrange the letters in MISSISSIPPI", 'R', "34650"),
    ("anagrams of banana", 'R', "60"),
    ("average of 2.3, 1.7 and 3.0 with weights 2, 1, 1", 'R', "93/40"),
    ("how many 4 digit pins", 'R', "10000"),
    ("how many 4 digit numbers", 'R', "9000"),
    ("how many license plates with 3 letters and 3 digits", 'R', "17576000"),
    ("passwords of length 8 with lowercase letters", 'R', "208827064576"),
    ("handshakes among 10 people", 'R', "45"),
    ("how many ways to seat 6 people around a circular table", 'R', "120"),
    ("distribute 10 identical candies among 4 children", 'R', "286"),
    ("how many committees of 3 can be formed from 10 people", 'R', "120"),
    ("combinations of 3 from 20", 'R', "1140"),
    ("permutations of 3 from 20", 'R', "6840"),
    ("P(X<1.96)", 'E', "0.9750021048517795658634157"),
    ("P(X < 1.96)", 'E', "0.9750021048517795658634157"),
    ("P(Z > 2)", 'E', "0.02275013194817920720028264"),
    ("P(-1<Z<1)", 'E', "0.6826894921370858971704651"),
    ("P(|Z|>1.96)", 'E', "0.04999579029644086827316854"),
    ("P(Z ≤ -1.5)", 'E', "0.06680720126885806600449404"),
    ("normal cdf 1.96", 'E', "0.9750021048517795658634157"),
    ("P(X>110) for N(100,15^2)", 'E', "0.2524925375469229130640618"),
    ("P(X < 130) normal mean 100 sd 15", 'E', "0.9772498680518207927997174"),
    ("normal distribution with mean 50 and standard deviation 10, probability of more than 65", 'E', "0.06680720126885806600449404"),
    ("what percent of people score below 120 if mean 100 and sd 15", 'E', "0.9087887802741321301661473"),
    ("what percentage score between 85 and 115 if iq mean is 100 and standard deviation is 15", 'E', "0.6826894921370858971704651"),
    ("binomial n=10 p=0.3 P(X=4)", 'R', "200120949/1000000000"),
    ("P(X<=3) where X~Binomial(10,0.5)", 'R', "11/64"),
    ("probability of 4 successes in a binomial distribution with n=10 and p=0.3", 'R', "200120949/1000000000"),
    ("poisson mean 3 P(X=2)", 'E', "0.2240418076553877434070409"),
    ("poisson(3) P(X>=2)", 'E', "0.8008517265285442280826303"),
    ("a call center averages 3 calls per minute, probability of 5 calls in a minute", 'E', "0.1008188134449244845331684"),
    ("a store averages 4 customers per hour, probability of at least 3 customers in 2 hours", 'E', "0.9862460322559970146083230"),
    ("geometric p=0.2 P(X=3)", 'R', "16/125"),
    ("exponential rate 0.5 P(X>3)", 'E', "0.2231301601484298289332805"),
    ("exponential mean 5 P(X<3)", 'E', "0.4511883639059735673715411"),
    ("uniform from 0 to 10 P(X<3)", 'R', "3/10"),
    ("uniform 0 to 10 P(X<3)", 'R', "3/10"),
    ("P(2<X<5) uniform(0,10)", 'R', "3/10"),
    ("hypergeometric(52,4,5) P(X=2)", 'R', "2162/54145"),
    ("P(T>2.1) df=15", 'E', "0.02652762807602136737600354"),
    ("P(F>4) df 3, 20", 'E', "0.02207699966236242918820811"),
    ("chi-square df 3 P(X>7.81)", 'E', "0.05010605635000593256341571"),
    ("inverse normal 0.975", 'E', "1.959963984540054235524594"),
    ("95th percentile of normal mean 100 sd 15", 'E', "124.6728044042720907229577"),
    ("90th percentile of the standard normal", 'E', "1.281551565544600466965103"),
    ("t critical value 95% df 10", 'E', "2.228138851986274748395491"),
    ("t critical value alpha 0.05 df 10 one tailed", 'E', "1.812461122811676413625524"),
    ("z critical value for 95% confidence", 'E', "1.959963984540054235524594"),
    ("chi-square critical value 0.05 df 3", 'E', "7.814727903251179955268995"),
    ("p-value for z = 2.1", 'E', "0.03572884112563311356784848"),
    ("p-value for t=2.3 df=15", 'E', "0.03622429738265152009827236"),
    ("p value chi-square 7.8 df 3", 'E', "0.05033109785985335061652497"),
    ("mean of binomial n=10 p=0.3", 'R', "3"),
    ("variance of poisson(3)", 'R', "3"),
    ("expected value of geometric p=1/6", 'R', "6"),
    ("what percent of data is within 2 standard deviations of the mean", 'E', "0.9544997361036415855994347"),
    ("percentile of 120 with mean 100 sd 15", 'E', "0.9087887802741321301661473"),
    ("standard deviation of 1,2,3,4,5", 'E', "1.581138830084189665999447"),
    ("what is the standard deviation of 1, 2, 3, 4 and 5?", 'E', "1.581138830084189665999447"),
    ("population standard deviation of 1,2,3,4,5", 'E', "1.414213562373095048801689"),
    ("population standard deviation of 2,4,4,4,5,5,7,9", 'R', "2"),
    ("variance of 2,4,4,4,5,5,7,9", 'R', "32/7"),
    ("population variance of 2,4,4,4,5,5,7,9", 'R', "4"),
    ("mean of 1,2,3,4", 'R', "5/2"),
    ("average of 5 and 7", 'R', "6"),
    ("average of 80, 85, 90 and 95", 'R', "175/2"),
    ("median of 3 1 2", 'R', "2"),
    ("median of 4,1,3,2", 'R', "5/2"),
    ("mode of 1 2 2 3", 'R', "2"),
    ("mode of 1 2 3", 'W', "no mode"),
    ("mean, median and mode of 1, 2, 2, 3, 9", 'W', "Mean: 3.4; Median: 2; Mode: 2"),
    ("quartiles of 1,2,3,4,5,6,7,8,9", 'W', "Q1 = 2.5, Q2 = 5, Q3 = 7.5"),
    ("iqr of 1,2,3,4,5,6,7,8", 'R', "4"),
    ("range of 3, 9, 1", 'R', "8"),
    ("five number summary of 1,3,5,7,9,11", 'W', "1, 3, 6, 9, 11"),
    ("geometric mean of 2 and 8", 'R', "4"),
    ("harmonic mean of 2, 3, 6", 'R', "3"),
    ("rms of 3, 4", 'E', "3.535533905932737622004222"),
    ("70th percentile of 1,2,3,4,5,6,7,8,9,10", 'R', "73/10"),
    ("outliers in 1,2,3,4,5,6,7,100", 'W', "100"),
    ("z score of 85 with mean 75 and sd 5", 'R', "2"),
    ("z score for x=130 mean=100 sd=15", 'R', "2"),
    ("z score of 4 in 1,2,3,4,5", 'E', "0.6324555320336758663997787"),
    ("weighted average of 90, 80 with weights 0.3, 0.7", 'R', "83"),
    ("weighted average 90 (30%), 80 (70%)", 'R', "83"),
    ("weighted average 90 weight 2, 80 weight 3", 'R', "84"),
    ("correlation of (1,2),(2,3),(3,5)", 'E', "0.9819805060619657156974387"),
    ("r squared of (1,2),(2,3),(3,5)", 'R', "27/28"),
    ("linear regression (1,2),(2,3),(3,5) predict y at x = 5", 'R', "47/6"),
    ("correlation between 1,2,3,4 and 2,4,5,9", 'E', "0.9647638212377321361920415"),
    ("linear regression (1,2),(2,3),(3,5),(4,4)", 'W', "y = 0.8 x + 1.5"),
    ("line of best fit x: 1,2,3 y: 2,4,6", 'W', "y = 2 x"),
    ("covariance of 1,2,3 and 4,6,9", 'R', "5/2"),
    ("spearman correlation 1,2,3,4 and 1,3,2,4", 'R', "4/5"),
    ("t-test 5,6,7,8 vs 8,9,9,10", 'E', "0.02167930774916606642774742"),
    ("paired t-test 5,6,7,8 and 8,9,9,10", 'E', "0.003239037076544417036045456"),
    ("one sample t-test 5,6,7,8 mu = 5", 'E', "0.1027280788583990083855500"),
    ("t-test sample mean 52, population mean 50, sd 5, n 30", 'E', "0.03664468394850522939692086"),
    ("chi-square test observed 10,20,30 expected 20,20,20", 'E', "0.006737946999085467096636048"),
    ("chi-square test of independence (10,20),(30,40)", 'E', "0.3729984836134871170464961"),
    ("95% confidence interval for 1,2,3,4,5", 'I', "1.0367568385224423023 4.9632431614775576977"),
    ("99% confidence interval with mean 50, standard deviation 10, sample size 25", 'I', "44.406120990451087413 55.593879009548912587"),
    ("95% confidence interval for 60 out of 100", 'I', "0.50398176647289379392 0.69601823352710620608"),
    ("margin of error for a poll of 1000 people", 'E', "0.03098975161522808155323274"),
    ("sample size for 95% confidence and 3% margin of error", 'R', "1068"),
    ("what do i need on the final to get a 90 if my current grade is 85 and the final is worth 30%", 'R', "305/3"),
    ("what is 15% of 80", 'R', "12"),
    ("15 percent of 80", 'R', "12"),
    ("fifteen percent of 80", 'R', "12"),
    ("20 is what percent of 80", 'R', "1/4"),
    ("what percent of 80 is 20", 'R', "1/4"),
    ("12 is 15% of what number", 'R', "80"),
    ("percent change from 50 to 75", 'R', "1/2"),
    ("percentage decrease from 80 to 60", 'R', "-1/4"),
    ("increase 80 by 15%", 'R', "92"),
    ("80 - 15%", 'R', "68"),
    ("percent difference between 40 and 60", 'R', "2/5"),
    ("45 out of 60 as a percentage", 'R', "3/4"),
    ("15% tip on 45.60", 'R', "171/25"),
    ("18% tip on $64.20 split 3 ways", 'R', "6313/250"),
    ("20% off 45", 'R', "36"),
    ("$45 with 20% off then 10% off", 'R', "162/5"),
    ("original price if 20% off is 36", 'R', "45"),
    ("8.25% sales tax on $45", 'R', "3897/80"),
    ("20% vat included in 120", 'R', "100"),
    ("25% markup on cost 80", 'R', "100"),
    ("3:4 = x:12", 'R', "9"),
    ("3 is to 4 as 9 is to what", 'R', "12"),
    ("if 3 apples cost $2, how much do 12 apples cost?", 'R', "8"),
    ("5 workers take 6 days, how long do 3 workers take", 'R', "10"),
    ("simplify the ratio 12:18", 'W', "2:3"),
    ("divide 100 in the ratio 2:3", 'W', "40 : 60"),
    ("a train leaves at 3pm going 60 mph, how far by 5:30pm", 'R', "150"),
    ("how far do you go in 3 hours at 55 mph", 'R', "165"),
    ("how long to drive 300 miles at 65 mph", 'S', "216000/13"),
    ("average speed for 150 miles in 2.5 hours", 'R', "60"),
    ("i drive there at 60 mph and back at 40 mph, what is my average speed", 'R', "48"),
    ("average speed 30 mph for 2 hours and 60 mph for 1 hour", 'R', "40"),
    ("two trains 300 miles apart travel towards each other at 60 mph and 40 mph, when do they meet", 'S', "10800"),
    ("a car leaves at 2pm at 50 mph, another car leaves at 3pm at 70 mph, when does it catch up", 'K', "63000 0"),
    ("alice can paint a house in 3 hours and bob in 6 hours, how long together", 'S', "7200"),
    ("one pipe fills a tank in 4 hours and another drains it in 6 hours how long together", 'S', "43200"),
    ("fuel cost for 300 miles at 25 mpg with gas at $3.50 per gallon", 'R', "42"),
    ("if i leave at 9:30 am and drive 120 miles at 60 mph when do i arrive", 'K', "41400 0"),
    ("mortgage 300000 at 6% for 30 years", 'R', "21216411515937480925852945000917772298924201124730431018082793574256389172957171481051320668621385573927627173331224494603355061253365905301533934504758143353538082161832585335388459842186155703761598831305013842218126566471200812534322518272498430946199032595376601625645380047252446287101121132899186103415699667300171157889439826418562782180451761044300294531497016530028380191349741758156397399264266495579276862016568081822299168727405009197522001705063443504529886633983039266614917262883569219120129844814656622702907439372484982270577716011960226335015720696963402787656466630712883949734332365439054153544326666254420166442515753324671791087123990646736600107034314395012583689761801772014002370696967425066847469021250986185904083545834105572565167102354261042183369113023784574869316290991007622369349334771843717308001500/11795731761184487389345816070489177838573784867578634141347904744638717090190172543903848114029488346253149806220816329735570040835577270201022623003172095569025388107888390223592306561457437135841065887536675894812084377647467208356215012181665620630799355063584401083763586698168297524734080755266124068943799778200114105259626550945708521453634507362866863020998011020018920127566494505437598266176177663719517908011045387881532779151603339465014667803375629003019924422655359511076611508589046146080086563209771081801938292914989988180385144007973484223343813797975601858437644420475255966489554910292702769029551110836280110961677168883114527391415993764491066738022876263341722459841201181342668247131311616711231646014167324123936055697222737048376778068236174028122246075349189716579544193994005081579566223181229144872001"),
    ("monthly payment on a 300,000 mortgage at 6% over 30 years", 'R', "21216411515937480925852945000917772298924201124730431018082793574256389172957171481051320668621385573927627173331224494603355061253365905301533934504758143353538082161832585335388459842186155703761598831305013842218126566471200812534322518272498430946199032595376601625645380047252446287101121132899186103415699667300171157889439826418562782180451761044300294531497016530028380191349741758156397399264266495579276862016568081822299168727405009197522001705063443504529886633983039266614917262883569219120129844814656622702907439372484982270577716011960226335015720696963402787656466630712883949734332365439054153544326666254420166442515753324671791087123990646736600107034314395012583689761801772014002370696967425066847469021250986185904083545834105572565167102354261042183369113023784574869316290991007622369349334771843717308001500/11795731761184487389345816070489177838573784867578634141347904744638717090190172543903848114029488346253149806220816329735570040835577270201022623003172095569025388107888390223592306561457437135841065887536675894812084377647467208356215012181665620630799355063584401083763586698168297524734080755266124068943799778200114105259626550945708521453634507362866863020998011020018920127566494505437598266176177663719517908011045387881532779151603339465014667803375629003019924422655359511076611508589046146080086563209771081801938292914989988180385144007973484223343813797975601858437644420475255966489554910292702769029551110836280110961677168883114527391415993764491066738022876263341722459841201181342668247131311616711231646014167324123936055697222737048376778068236174028122246075349189716579544193994005081579566223181229144872001"),
    ("30 year mortgage of $300,000 at 6%", 'R', "21216411515937480925852945000917772298924201124730431018082793574256389172957171481051320668621385573927627173331224494603355061253365905301533934504758143353538082161832585335388459842186155703761598831305013842218126566471200812534322518272498430946199032595376601625645380047252446287101121132899186103415699667300171157889439826418562782180451761044300294531497016530028380191349741758156397399264266495579276862016568081822299168727405009197522001705063443504529886633983039266614917262883569219120129844814656622702907439372484982270577716011960226335015720696963402787656466630712883949734332365439054153544326666254420166442515753324671791087123990646736600107034314395012583689761801772014002370696967425066847469021250986185904083545834105572565167102354261042183369113023784574869316290991007622369349334771843717308001500/11795731761184487389345816070489177838573784867578634141347904744638717090190172543903848114029488346253149806220816329735570040835577270201022623003172095569025388107888390223592306561457437135841065887536675894812084377647467208356215012181665620630799355063584401083763586698168297524734080755266124068943799778200114105259626550945708521453634507362866863020998011020018920127566494505437598266176177663719517908011045387881532779151603339465014667803375629003019924422655359511076611508589046146080086563209771081801938292914989988180385144007973484223343813797975601858437644420475255966489554910292702769029551110836280110961677168883114527391415993764491066738022876263341722459841201181342668247131311616711231646014167324123936055697222737048376778068236174028122246075349189716579544193994005081579566223181229144872001"),
    ("monthly payment on a $25,000 car loan at 5.9% for 5 years", 'R', "1890678642162299261031560677345590494823323825825772647431557438257852631834654746606582229867595477579131614563366094732355258071602180057006085024364037095899889909896705722909194391109984308950732346566425197949647353966015220150628954733210025/3921280949150885095210192535154532727144499504960838784210365373758801072553123362223041870109251343016663982888402126636110574141848244531574929011775217051388934860176588932142598436149024886378839429692950762980181862774361113089862682575268"),
    ("mortgage 300000 at 0% for 30 years", 'R', "2500/3"),
    ("compound interest on 1000 at 5% for 10 years", 'R', "16679880978201/10240000000"),
    ("$1000 at 5% for 10 years compounded monthly", 'R', "6950965116196743359173829349120868865774271995131961126253937796283842523985956755088803259224644329169182893082738719102738054904750061368927805360557954134571166860393812887172308732083491853777074736486123080646535079247970280793920889742983328663494297188702424159621288653764252801/4220355211032218934898582565054828354949157349275976687571155645020188379262469074381242813842332716368892570411882201232011650564985382951488860425033982077489381376000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000"),
    ("1000 at 5% compounded continuously for 10 years", 'E', "1648.721270700128146848651"),
    ("invest 1000 at 7% for 2.5 years", 'E', "1184.293768749966867780372"),
    ("save 500 a month for 10 years at 5%", 'R', "2730609905164524424275246784066040510825114645855984438682782151263654144723487680707560445382311612800290322670856517870726404339764678417438944935523972057081785484393812887172308732083491853777074736486123080646535079247970280793920889742983328663494297188702424159621288653764252801/35169626758601824457488188042123569624576311243966472396426297041834903160520575619843690115352772636407438086765685010266763754708211524595740503541949850645744844800000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000000"),
    ("present value of 10000 in 5 years at 6%", 'R', "3125000000000/418195493"),
    ("simple interest on 1000 at 5% for 3 years", 'R', "150"),
    ("apr to apy 5% compounded monthly", 'R', "1868450286128943065061084481/36520347436056576000000000000"),
    ("effective annual rate of 12% compounded quarterly", 'R', "12550881/100000000"),
    ("convert 5% apy to apr", 'E', "0.04888948540377961926503523"),
    ("how long to double money at 7%", 'E', "10.24476835105872035959563"),
    ("cagr from 1000 to 2000 in 5 years", 'E', "0.1486983549970350067986269"),
    ("roi invested 1000 returned 1250", 'R', "1/4"),
    ("100 dollars in 10 years at 3% inflation", 'R', "134391637934412192049/1000000000000000000"),
    ("purchasing power of $100 after 10 years at 3% inflation", 'R', "10000000000000000000000/134391637934412192049"),
    ("$25 an hour annual salary", 'R', "52000"),
    ("how much can i borrow at 6% for 30 years paying 1500 a month", 'R', "1179573176118448738934581607048917783857378486757863414134790474463871709019017254390384811402948834625314980622081632973557004083557727020102262300317209556902538810788839022359230656145743713584106588753667589481208437764746720835621501218166562063079935506358440108376358669816829752473408075526612406894379977820011410525962655094570852145363450736286686302099801102001892012756649450543759826617617766371951790801104538788153277915160333946501466780337562900301992442265535951107661150858904614608008656320977108180193829291498998818038514400797348422334381379797560185843764442047525596648955491029270276902955111083628011096167716888311452739141599376449106673802287626334172245984120118134266824713131161671123164601416732412393605569722273704837677806823617402812224607534918971657954419399400508157956622318122914487200100000/4714758114652773539078432222426171621983155805495651337351731905390308705101593662455849037471419016428361594073605443245190013611859090067007541001057365189675129369296130074530768853819145711947021962512225298270694792549155736118738337393888540210266451687861467027921195566056099174911360251755374689647933259400038035086542183648569507151211502454288954340332670340006306709188831501812532755392059221239839302670348462627177593050534446488338222601125209667673308140885119837025537169529682048693362187736590360600646097638329996060128381335991161407781271265991867286145881473491751988829851636764234256343183703612093370320559056294371509130471997921497022246007625421113907486613733727114222749043770538903743882004722441374645351899074245682792259356078724676040748691783063238859848064664668360526522074393743048290667"),
    ("days until christmas", 'R', "2"),
    ("how many days until christmas?", 'R', "2"),
    ("days between march 1 2024 and april 1 2024", 'R', "31"),
    ("how many days between 2024-01-01 and 2024-12-31", 'R', "365"),
    ("days since July 20 1969", 'R', "20975"),
    ("business days between 2024-03-01 and 2024-04-01", 'R', "21"),
    ("what date is 90 days from now", 'D', "2027-03-23"),
    ("90 days after March 1 2024", 'D', "2024-05-30"),
    ("3 weeks before christmas", 'D', "2026-12-04"),
    ("2024-01-31 + 1 month", 'D', "2024-02-29"),
    ("100 days ago", 'D', "2026-09-14"),
    ("what day of the week was july 4 1776", 'W', "Thursday"),
    ("what day was 12 may 1990", 'W', "Saturday"),
    ("is 2024 a leap year", 'W', "Yes"),
    ("is 1900 a leap year?", 'W', "No"),
    ("how old is someone born on may 12 1990", 'R', "36"),
    ("iso week of 2024-12-30", 'W', "Week 1 of 2025"),
    ("how many days in february 2024", 'R', "29"),
    ("when is easter 2025", 'D', "2025-04-20"),
    ("when is thanksgiving 2026", 'D', "2026-11-26"),
    ("100th day of 2024", 'D', "2024-04-09"),
    ("10 business days from 2024-12-20", 'D', "2025-01-03"),
    ("3pm to 5:30pm", 'S', "9000"),
    ("how many hours is 9 to 5", 'S', "28800"),
    ("how long is it from 10pm to 6am", 'S', "28800"),
    ("9:00 to 17:30", 'S', "30600"),
    ("what time is it 5 hours after 3pm", 'K', "72000 0"),
    ("45 minutes before noon", 'K', "40500 0"),
    ("add 90 minutes to 10:45", 'K', "44100 0"),
    ("11pm + 3 hours", 'K', "7200 1"),
    ("2 hours 45 minutes + 1 hour 30 minutes", 'S', "15300"),
    ("3 times 45 minutes", 'S', "8100"),
    ("from 9:15 am to 5 pm with a 30 minute break", 'S', "26100"),
    ("how many minutes in 3 hours", 'R', "180"),
    ("convert 3.5 hours to minutes", 'R', "210"),
    ("probability that at least one of 3 coins lands heads", 'R', "7/8"),
    ("What's the chance of getting exactly two heads when I toss a coin four times?", 'R', "3/8"),
    ("probability of getting heads 3 times in 5 flips", 'R', "5/16"),
    ("if you flip 3 coins what's the probability they are all heads", 'R', "1/8"),
    ("what is the probability of rolling two sixes", 'R', "1/36"),
    ("if I roll two dice, what is the probability that the sum is greater than 8?", 'R', "5/18"),
    ("roll 2 dice probability both are even", 'R', "1/4"),
    ("how many outcomes when rolling 3 dice", 'R', "216"),
    ("probability of drawing a king then a queen", 'R', "4/663"),
    ("probability of drawing a king and a queen", 'R', "8/663"),
    ("probability of drawing an ace then a spade", 'R', "1/52"),
    ("how many ways to pick 5 cards from a deck", 'R', "2598960"),
    ("how many ways can 3 people sit in 5 chairs", 'R', "60"),
    ("number of ways to choose a president, vice president and secretary from 10 people", 'R', "720"),
    ("how many 3 letter words can be made", 'R', "17576"),
    ("if 30% of people are left handed what is the probability that 3 of 10 are left handed", 'R', "66706983/250000000"),
    ("a basketball player makes 80% of free throws. probability of making 7 of 10", 'R', "393216/1953125"),
    ("chance of rain is 30% each day, probability it rains at least once in 5 days", 'R', "83193/100000"),
    ("heights are normally distributed with mean 170 cm and sd 10 cm, what percent are taller than 185 cm", 'E', "0.06680720126885806600449404"),
    ("what z score corresponds to 95%", 'E', "1.644853626951472714863849"),
    ("top 10% cutoff mean 500 sd 100", 'E', "628.1551565544600466965103"),
    ("standard normal P(0 < Z < 1.5)", 'E', "0.4331927987311419339955060"),
    ("is 100 an outlier in 1,2,3,4,5,6,7,100", 'W', "Yes"),
    ("average of 1/2 and 1/3", 'R', "5/12"),
    ("mean({1,2,3})", 'R', "2"),
    ("200 increased by 10% then decreased by 10%", 'R', "198"),
    ("my salary went from 50000 to 55000, what percent raise is that", 'R', "1/10"),
    ("what is the interest on a $5000 loan at 6% for 2 years", 'R', "679426659598122519058775498640119752916565889666602875600/2133387031909517609304823750309063692518962297803044801"),
    ("4.5% APY on 10000 for 1 year", 'R', "10450"),
    ("total interest on a 30 year mortgage of 300000 at 6%", 'R', "4099188617382146916503315379183644676040576944629364924105434263340684975207529970007321006494852302738000840532995919136536809800538544848245429520761302936566093145893213653662153574749784912601855813008802214754900250635392130005491602923599748951391845215260256260103260807560391405936179381263869776546511946768027385262310372226970045148872281767088047125039522644804540830615958681305023583882282639292684297922650893091567866996384801471603520272810150960724781861437286282658386762061371075059220775170345059632465190299597597163292434561913636213602515311514144446025034660914061431957493178470248664567092266600707226630802520531947486573939838503477856017125490303202013390361888283522240379311514788010695595043400157789744653367333456891610426736376681766749339058083805531979090606558561219579095893563494994769280240000/11795731761184487389345816070489177838573784867578634141347904744638717090190172543903848114029488346253149806220816329735570040835577270201022623003172095569025388107888390223592306561457437135841065887536675894812084377647467208356215012181665620630799355063584401083763586698168297524734080755266124068943799778200114105259626550945708521453634507362866863020998011020018920127566494505437598266176177663719517908011045387881532779151603339465014667803375629003019924422655359511076611508589046146080086563209771081801938292914989988180385144007973484223343813797975601858437644420475255966489554910292702769029551110836280110961677168883114527391415993764491066738022876263341722459841201181342668247131311616711231646014167324123936055697222737048376778068236174028122246075349189716579544193994005081579566223181229144872001"),
    ("interest on 5000 at 3% for 2 years", 'R', "10609/2"),
    ("if 3 pens cost 4.50 how much do 7 pens cost", 'R', "21/2"),
    ("if 2 pizzas feed 5 people how many pizzas for 20 people", 'R', "8"),
    ("how many mondays in 2027", 'R', "52"),
    ("how many weekdays in january 2027", 'R', "21"),
    ("how many fridays in 2027", 'R', "53"),
    ("how many sundays between march 1 2024 and march 31 2024", 'R', "5"),
    ("how many months between january 2020 and march 2021", 'R', "14"),
    ("how many days old am i if i was born on 1 january 2000", 'R', "9853"),
    ("a train leaves at 9:15 am and arrives at 1:45 pm how long is the trip", 'S', "16200"),
    ("it takes 45 minutes to get there and i need to arrive at 9am when should i leave", 'K', "29700 0"),
    ("probability that a card is not a king", 'R', "12/13"),
    ("probability of not rolling a 6 in 4 rolls", 'R', "625/1296"),
    ("probability of not drawing an ace in 5 cards", 'R', "35673/54145"),
    ("probability of rolling a 6 twice", 'R', "1/36"),
    ("probability of rolling a 6 twice in 5 rolls", 'R', "625/3888"),
    ("roll a die 3 times probability of getting a 5", 'R', "91/216"),
    ("probability of rolling a 3 and a 4 with two dice", 'R', "1/18"),
    ("probability both cards are aces", 'R', "1/221"),
    ("probability of 3 girls in 5 children", 'R', "5/16"),
    ("split $90 between 4 people", 'R', "45/2"),
    ("probability of rolling a 1, 2 or 3", 'R', "1/2"),
    ("probability of heads then tails", 'R', "1/4"),
    ("flip a coin twice probability of one head and one tail", 'R', "1/2"),
    ("probability of 3 heads in 5 flips of a coin with 60% heads", 'R', "216/625"),
    ("binomial distribution 10 trials 30% success probability of 4 successes", 'R', "200120949/1000000000"),
    ("probability of drawing a heart twice in a row", 'R', "1/17"),
    ("t-test 1,2,3 4,5,6", 'E', "0.02131164112875672584745998"),
    ("how many days between monday and friday", 'R', "4"),
    ("average of 60 mph and 40 mph", 'R', "50"),
    ("when is mother's day 2027", 'D', "2027-05-09"),
    ("when is labor day 2027", 'D', "2027-09-06"),
    ("what is 13:00 in 12 hour time", 'K', "46800 0"),
    ("how many years between 1990 and 2024", 'R', "34"),
    ("days till halloween", 'R', "312"),
    ("half an hour before 10am", 'K', "34200 0"),
    ("time from 11:50 pm to 12:10 am", 'S', "1200"),
    ("12am to 12pm", 'S', "43200"),
];
fn rat(s: &str) -> Rat {
    match s.split_once('/') {
        Some((a, b)) => rat(a) / rat(b),
        None => Rat::parse(s).unwrap_or_else(|| panic!("bad number {s}")),
    }
}
fn close(lo: &Rat, hi: &Rat, x: &Rat, digits: i64) -> bool {
    let slack = x.abs() * Rat::from(10).pow(-digits);
    lo - &slack <= *x && *x <= hi + &slack && (hi - lo) <= slack
}
#[test]
fn truths() {
    let mut bad = vec![];
    for (q, kind, want) in TRUTHS {
        let a = match ask(q, today()) {
            Some(Ok(a)) => a,
            other => {
                bad.push(format!("{q}: {}", if let Some(Err(e)) = other { e } else { "not recognised".into() }));
                continue;
            }
        };
        let ok = match (kind, &a.value) {
            ('R', Value::Rational(x)) => *x == rat(want),
            ('E', Value::Real(v)) => close(&v.lo, &v.hi, &rat(want), 22),
            ('D', Value::Date(d)) => d.iso() == *want,
            ('K', Value::Clock { seconds, day }) => format!("{seconds} {day}") == *want,
            ('S', Value::Duration(x)) => *x == rat(want),
            ('I', Value::Between(a, b)) => want.split_once(' ').is_some_and(|(x, y)| close(&a.lo, &a.hi, &rat(x), 17) && close(&b.lo, &b.hi, &rat(y), 17)),
            ('W', _) => a.result == *want,
            _ => false,
        };
        if !ok {
            bad.push(format!("{q}: got {} {:?}, want {kind} {want}", a.result, a.value).chars().take(400).collect());
        }
        // Every answer explains itself
        if a.title.is_empty() || a.read_as.is_empty() || a.result.is_empty() || a.reason.is_empty() || a.result.contains("NaN") {
            bad.push(format!("{q}: incomplete answer"));
        }
        if matches!(a.value, Value::Real(_)) && a.status == Status::Exact {
            bad.push(format!("{q}: a real number called exact"));
        }
    }
    assert!(TRUTHS.len() >= 200);
    assert!(bad.is_empty(), "{} of {} wrong:\n{}", bad.len(), TRUTHS.len(), bad.join("\n"));
}
#[test]
fn spelling_and_punctuation_do_not_matter() {
    for (q, ..) in TRUTHS {
        let a = ask(q, today());
        let shout = q.to_uppercase();
        if !q.contains("MISSISSIPPI") {
            let b = ask(&shout, today());
            assert_eq!(a.as_ref().map(|a| a.as_ref().map(|a| &a.result)), b.as_ref().map(|a| a.as_ref().map(|a| &a.result)), "{shout}");
        }
        let polite = format!("  Please tell me: {} ? ", q.trim_end_matches('?'));
        let b = ask(&polite, today());
        assert_eq!(a.as_ref().map(|a| a.as_ref().map(|a| &a.result)), b.as_ref().map(|a| a.as_ref().map(|a| &a.result)), "{polite}");
    }
}
/// Questions for the algebra engine, the unit converter or nobody.
#[test]
fn leaves_others_alone() {
    for q in [
        "", " ", "?", "x", "Head", "heads", "Tally", "histogram", "Head[{1,2}]", "tail", "7", "2 + 3", "2+2=4", "10/3", "3.14", "1,2,3", "x^2 + 1", "integrate x^2", "integral of sin x from 0 to pi", "derivative of x^3", "solve x^2 = 4", "solve 2x + 3 = 7", "x + 5 = 10", "factor 12", "factor x^2 - 1",
        "Mean[{1,2,3}]", "Binomial[5, 2]", "StandardDeviation[{1,2}]", "5!", "sqrt 2", "log 100", "sin 30 degrees", "60 mph to m/s", "100 miles to km", "5 km in miles", "32 F to C", "mass of the earth", "mean value theorem", "normal vector to a plane", "range of f(x) = x^2",
        "mode", "mean", "average", "the average person", "variance", "limit of 1/x as x goes to 0", "is 7 prime", "prime factors of 60", "next prime after 100", "the 10th prime", "gcd of 12 and 18", "area of a circle radius 3", "volume of a sphere", "f(x) = 3x + 2",
        "sum of 1/n^2 from 1 to infinity", "2^10", "matrix {{1,2},{3,4}}", "plot x^2", "hello", "who are you", "may i ask something", "what is the weather today", "p(x) = x^2 + 1", "a*b + c", "3 x 4", "i^2", "e^x", "P(A|B)", "y = 2x + 1", "how are you", "what is pi", "convert 5 kg to pounds", "what is 7 times 8",
        "the interest of the public", "date palm", "second derivative", "minute details", "distance between (1,2) and (3,4)", "slope of the line through (1,2) and (3,4)", "midpoint of (1,2) and (3,4)", "rate of change of x^2 at 3", "speed of light", "age of the universe", "population of france",
    ] {
        let a = ask(q, today());
        assert!(a.is_none(), "{q} was taken: {:?}", a.map(|a| a.map(|a| (a.title, a.read_as, a.result))));
    }
}
/// Clearly ours, but wrong, incomplete or unknowable: an explanation instead of a guess.
#[test]
fn refuses_with_a_reason() {
    for (q, part) in [
        ("P(X=3)", "distribution"), ("biased coin 3 heads in 5 flips", "probability of heads"), ("mortgage 300000 at 6%", "how long"), ("mortgage 300000 at 6 for 30 years", "percent sign"), ("loan of -5000 at 5% for 3 years", "greater than 0"),
        ("february 30 2024 to today", "29 days"), ("days until diwali", "Moon"), ("days between 2024-13-01 and 2024-12-01", "month"), ("odds of winning the lottery", "how many numbers"), ("P(X<3) binomial n=10 p=1.5", "between 0 and 1"), ("P(X<3) normal mean 0 sd 0", "greater than 0"),
        ("P(X<3) normal mean 0 sd -2", "greater than 0"), ("binomial distribution P(X=2)", "number of trials"), ("t critical value 95%", "degrees of freedom"), ("P(T>2)", "degrees of freedom"), ("harmonic mean of 1, 0, 2", "greater than 0"), ("correlation between 1,2,3 and 4,5", "same length"),
        ("correlation between 1,1,1 and 4,5,6", "undefined"), ("t-test 5,5,5 vs 5,5,5", "vary"), ("z score of 5 with mean 3 and sd 0", "greater than 0"), ("weighted average of 90, 80 with weights 0.3", "one weight"), ("average of 10%, 20", "percent"), ("standard deviation of 3, 4, 5 mean 4", "before the word"), ("probability of 2.5 heads in 5 flips", "2.5"), ("probability that at least 3 of 10 are not left handed if 30% are left handed", "not"), ("average of 5 apples and 7", "apples"),
        ("what was 100 dollars in 1980 worth today with inflation", "price history"), ("poker hand flush with 7 cards", "five cards"), ("probability of a 9 on a d6 at least one 9", "no 9"), ("probability of drawing 60 aces in 60 cards", "52"), ("how many ways can i not arrange 5 books", "not"),
        ("probability of rolling 3 dice 5 times total 9", "several ways"), ("how long to pay off 5000 at 20% paying 50 a month on a credit card", "never"), ("chi-square test observed 1,2,3 expected 0,3,3", "greater than 0"), ("sample size for margin of error 0%", "greater than 0"),
        ("99.9999% confidence interval", "data"), ("100% confidence interval for 1,2,3", "strictly"), ("histogram with 5 bins", "numbers"), ("geometric mean of -1 and 4", ""), ("urn with 5 red balls probability of drawing a green ball", "everything"), ("bag with 5 red and 3 blue marbles, draw 9, probability all red", "only 8"),
    ] {
        match ask(q, today()) {
            Some(Err(e)) => assert!(e.contains(part) && !e.trim().is_empty(), "{q}: {e}"),
            o => panic!("{q}: {:?}", o.map(|a| a.map(|a| (a.read_as, a.result)))),
        }
    }
}
#[test]
fn needs_todays_date_only_when_it_matters() {
    assert!(matches!(ask("days until christmas", None), Some(Err(e)) if e.contains("today")));
    assert!(matches!(ask("how old is someone born on may 12 1990", None), Some(Err(e)) if e.contains("today")));
    for (q, kind, _) in TRUTHS.iter().filter(|t| "RESW".contains(t.1)).take(200) {
        let a = ask(q, None);
        assert!(matches!(a, Some(Ok(_))), "{q} {kind}: {a:?}");
    }
}
/// Where conventions differ, the other answer is shown.
#[test]
fn alternatives() {
    for (q, reading, result) in [
        ("standard deviation of 2,4,4,4,5,5,7,9", "population", "2"), ("quartiles of 1,2,3,4,5,6,7,8,9", "Excel", "Q1 = 3, Q2 = 5, Q3 = 7"), ("probability of 2 aces in 5 cards", "put back", "17280/371293"), ("probability of rolling a 6 with 2 dice", "at least one", "11/36"),
        ("probability of 3 heads in 5 flips", "at least 3", "1/2 (0.5)"), ("$45 with 20% off", "already", "$56.25"), ("average of 1,234 and 5", "thousands", "619.5"), ("odds of 3 to 1 as a probability", "against", "1/4"), ("p-value for z = 2.1", "One-sided", "0.017864421"),
        ("chi-square test of independence (10,20),(30,40)", "Yates", "χ² = 0.4464286, p = 0.504036"), ("5 choose 2", "order matters", "20"), ("days until christmas", "both", "3 days"), ("percent difference between 40 and 60", "40 to 60", "+50% (an increase)"), ("5 pm - 9:30 am", "same day", "7 hours 30 minutes"),
    ] {
        let Some(Ok(a)) = ask(q, today()) else { panic!("{q}") };
        assert!(a.alternatives.iter().any(|x| x.reading.contains(reading) && x.result == result), "{q}: {:?}", a.alternatives);
    }
}
#[test]
fn statuses_are_honest() {
    for (q, s) in [
        ("probability of 3 heads in 5 flips", Status::Exact), ("P(X<1.96)", Status::Enclosed), ("standard deviation of 1,2,3,4,5", Status::Enclosed), ("chi-square test observed 10,20,30 expected 20,20,20", Status::Estimate), ("confidence interval 60 out of 100", Status::Estimate),
        ("how many days in february 2024", Status::Exact), ("how many weeks in a year", Status::Estimate), ("1000 at 5% compounded continuously for 10 years", Status::Enclosed), ("margin of error for a poll of 1000 people", Status::Estimate),
    ] {
        let Some(Ok(a)) = ask(q, today()) else { panic!("{q}") };
        assert_eq!(a.status, s, "{q}");
        assert!(a.reason.len() > 10);
    }
}
fn next(s: &mut u64) -> usize {
    *s ^= *s << 13;
    *s ^= *s >> 7;
    *s ^= *s << 17;
    (*s >> 11) as usize
}
/// Shuffled and damaged questions, and numbers of absurd size: any answer, but no panic and no hang.
#[test]
fn hostile() {
    let huge = "9".repeat(400);
    let long = format!("mean of {}", (0..4000).map(|i| (i * 7919 % 1000).to_string()).collect::<Vec<_>>().join(","));
    let mut qs: Vec<String> = [
        "probability of H heads in H flips", "probability of 3 heads in H flips", "H choose 3", "H choose H", "how many ways to arrange H books", "mortgage H at 6% for 30 years", "mortgage 300000 at H% for 30 years", "mortgage 300000 at 6% for H years", "P(X<H)", "P(X<-H)", "poisson mean H P(X=2)",
        "binomial n=H p=0.5 P(X=3)", "binomial n=1000000 p=0.5 P(X<=500000)", "binomial n=100000 p=0.333333333333 P(X<=33000)", "P(T>2) df=H", "P(F>2) df H, H", "chi-square df H P(X>3)", "H days from now", "days between 2024-01-01 and H-01-01", "what is H% of H", "compound interest on 1000 at 5% for H years",
        "roll H dice", "probability of rolling a 7 with H dice", "probability of rolling a H with 2 dice", "birthday problem H people", "standard deviation of H, 1, 2", "geometric mean of H and 2", "lottery H from H", "password of length H with lowercase letters", "standard deviation of 1e400, 2", "poisson mean 1000000 P(X<=1000000)",
        "exponential rate H P(X>H)", "probability of 500 heads in a row in 1000 flips", "distribute H identical candies among H children", "3dH total 5", "1000d1000 total 500000", "geometric p=0.000000001 P(X>1000000000)", "z score of H with mean 1 and sd 2", "confidence interval mean H sd H n H", "3pm + H hours", "1 in H odds probability",
        "hypergeometric(1000000, 500000, 500000) P(X=250000)", "normal mean 0 sd 0.000000000000000000001 P(X<1)", "100000000th percentile of 1,2,3", "0th percentile of 1,2,3", "save 100 a month for 200 years at 1000%", "how long to double money at 0.0000001%", "how long to pay off 1000000 at 1% paying 834 a month", "how many people for a 100% chance of a shared birthday",
    ].iter().flat_map(|q| [q.replace('H', &huge), q.replace('H', "0"), q.replace('H', "0.5"), q.replace('H', "-3"), q.replace('H', "1000000007"), q.replace('H', "20000")]).collect();
    qs.extend(["\u{0}\u{1}", "٣ heads in ٥ flips", "probabilité de 3 faces", "日本 100% of", "🎲🎲 probability", "((((((((((", "%%%%", "$$$ 5 $", "5% 5% 5% 5%", "-", "--5", "1/0", "3/0 as a percent", "10% of 1/0", "P(X<1/0)", "mean of 1/0, 2", ":::", "25:99 to 3pm", "2024-02-30", "99/99/9999 to today", "0000-00-00 to today", "e\u{301} of 5%", "P(<)", "P(X<", "|Z|", "P(|>2)"].map(String::from));
    qs.push(long);
    qs.push("1 ".repeat(20_000));
    qs.push("probability of ".repeat(3000));
    qs.push("(".repeat(50_000));
    qs.push("100 days before ".repeat(500) + "today");
    for q in &qs {
        if let Some(Ok(a)) = ask(q, today()) {
            assert!(!a.result.is_empty() && !a.reason.is_empty(), "{}", &q.chars().take(80).collect::<String>());
        }
    }
}
#[test]
fn random_word_salad() {
    let words: Vec<&str> = TRUTHS.iter().flat_map(|t| t.0.split(' ')).collect();
    let mut s = 0x9e37_79b9_7f4a_7c15u64;
    for i in 0..4000 {
        let q = if i % 2 == 0 {
            // One question with a word dropped, doubled or replaced
            let mut w: Vec<&str> = TRUTHS[next(&mut s) % TRUTHS.len()].0.split(' ').collect();
            let k = next(&mut s) % w.len();
            match next(&mut s) % 3 { 0 => { w.remove(k); } 1 => w.insert(k, w[k]), _ => w[k] = words[next(&mut s) % words.len()] }
            w.join(" ")
        } else {
            (0..1 + next(&mut s) % 9).map(|_| words[next(&mut s) % words.len()]).collect::<Vec<_>>().join(" ")
        };
        if let Some(Ok(a)) = ask(&q, today()) {
            assert!(!a.result.is_empty(), "{q}");
            if let Value::Rational(x) = &a.value {
                assert!(!a.result.ends_with("[probability]") || !x.is_neg(), "{q}");
            }
        }
    }
}
