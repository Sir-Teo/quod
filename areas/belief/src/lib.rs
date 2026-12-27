//! Belief: how data change what one thinks. Bayes' theorem in fractions, a share after some tries, which of two is better, tests
//! one after the other, rates, averages, how many there are, and models of one's own with one to three unknowns.
//!
//! Typical questions: coin with 7 heads of 10, uniform prior | how sure is it that A is better than B, 12 of 100 against 18 of 110 |
//! two positive tests, prevalence 1%, sensitivity 90%, specificity 91% | bayes factor for 60 heads in 100 flips | german tank problem
//! 4 seen, largest 60 | P(A) = 0.01, P(B|A) = 0.9, P(B|not A) = 0.05 | posterior for likelihood p^7 (1-p)^3, p from 0 to 1
//! Truth: closed forms against sums and integrals of mpmath; the worked examples in the articles named with the entries; the
//! integrals and the walks against the closed forms
//! Traps: the prior is part of every answer and is always said; two results of one test are not independent; a high posterior is no
//! proof; a walk is never more than sampled and refused when the walks disagree
//! Later: models with levels, Hamiltonian sampling, checking a model against its own data, how many tries are still needed
#![forbid(unsafe_code)]
use quod_area::{Area, Basis::{Exact, Machine}, Entry};
mod amount;
mod cause;
mod curve;
mod own;
mod read;
mod share;
mod story;
mod words;

const PAIRS: &str = "Wikipedia, Conjugate prior, read on 27 December 2026; every example was worked again with mpmath by adding up or integrating prior times likelihood";
const BAYES: &str = "Bayes' theorem; the examples were worked again in Python with fractions";
const MPMATH: &str = "worked again with mpmath by integrating prior times likelihood";
macro_rules! chance { () => { "(how sure is it that|how sure can i be that|how sure are we that|how sure am i that|how certain is it that|how likely is it that|what is the probability that|what is the chance that|what are the chances that|what are the odds that|probability that|chance that|probability|chance|how confident can i be that|how confident can we be that|what's the probability that|what's the chance that)" } }
macro_rules! post { () => { "(posterior|posterior distribution|posterior probability|bayesian posterior|bayesian estimate|bayesian estimation|bayes estimate|bayesian update|bayesian analysis|bayesian inference|credible interval|95% credible interval|bayesian credible interval|95% bayesian interval|bayesian interval|update|belief|what do i know)" } }
macro_rules! of { () => { " [(of|for|after|with|from|given|on|:|about a coin after|for a coin with|of a coin with|for the coin with|after seeing)] " } }
macro_rules! prevalence { () => { "(prevalence|base rate|prior|incidence)" } }

pub const AREA: Area = Area::new("belief", "Belief and data", &[
    // ---------- what people type ----------
    Entry::kind("SeenTries", "how many of how many: 7 of 10, 7 heads in 10 flips, 7 heads and 3 tails", read::is_seen).read(read::seen).said(read::said_seen).samples(&[("7 of 10", "{7, 10}"), ("7 heads and 3 tails", "{7, 10}"), ("12/100", "{12, 100}")]),
    Entry::kind("TwoSeen", "two of these: 12 of 100 against 18 of 110", read::is_pair).read(read::pair).said(read::said_pair).samples(&[("12 of 100 against 18 of 110", "{{12, 100}, {18, 110}}"), ("a: 12/100, b: 18/110", "{{12, 100}, {18, 110}}")]),
    Entry::kind("SharePrior", "what was believed of a share before the data: uniform, Jeffreys, beta(2, 2)", read::is_prior).read(read::prior).said(read::said_prior).samples(&[("uniform", "{1, 1}"), ("beta(2, 2)", "{2, 2}"), ("jeffreys", "{1/2, 1/2}")]),
    Entry::kind("BeliefShare", "a chance from 0 to 1: 1%, 0.9, 1/6, 1 in 100", read::is_share).read(read::share).said(read::said_share).samples(&[("1%", "1/100"), ("0.9", "9/10"), ("1 in 100", "1/100")]),
    Entry::kind("BeliefShares", "several chances: 50%, 30% and 20%", read::is_shares).read(read::shares).said(read::said_shares).samples(&[("50%, 30% and 20%", "{1/2, 3/10, 1/5}")]),
    Entry::kind("ShareClaim", "where a share may lie: above 50%, below 0.1, between 40% and 60%", read::is_claim).read(read::claim).said(read::said_claim).samples(&[("above 50%", "{1/2, 1}"), ("between 40% and 60%", "{2/5, 3/5}")]),
    Entry::kind("TestAnswers", "results of tests one after the other: two positive tests; positive, then negative", read::is_results).read(read::results).said(read::said_results).samples(&[("two positive tests", "{\"positive\", \"positive\"}"), ("positive then negative", "{\"positive\", \"negative\"}")]),
    Entry::kind("ComingCount", "how many of the next tries: all, at least 2, exactly 3", share::is_count).read(share::count).said(share::said_count).samples(&[("at least 2", "{2, Infinity}"), ("all", "\"all\"")]),
    Entry::kind("NearValue", "a value with its standard deviation: 5.2 ± 0.3", read::is_near).read(read::near).said(read::said_near).samples(&[("5.2 ± 0.3", "{26/5, 3/10}"), ("100 with sd 15", "{100, 15}")]),
    Entry::kind("BeliefValues", "at least two values: 5, 7, 8", read::is_values).read(read::values).said(read::said_values).samples(&[("5, 7, 8", "{5, 7, 8}")]),
    Entry::kind("SeenEvents", "how many in how much time: 3 accidents in 5 years", read::is_events).read(read::events).said(read::said_events).samples(&[("3 accidents in 5 years", "{3, Quantity[5, \"yr\"]}")]),
    Entry::kind("BeliefFactor", "a number that is not negative", cause::is_factor).read(cause::factor).samples(&[("18", "18"), ("0.5", "1/2")]),
    Entry::kind("BeliefUnknowns", "one to three unknowns with their ranges: p from 0 to 1; n from 4 to 100 in whole numbers", own::is_unknowns).read(own::unknowns).said(own::said_unknowns).samples(&[("p from 0 to 1", "{{p, 0, 1}}"), ("n from 4 to 100 in whole numbers", "{{n, 4, 100, 1}}")]),
    Entry::kind("BeliefModel", "a model as {formula, unknowns, prior}, or the chance of the data as a number", own::is_model).samples(&[("{p^7 (1 - p)^3, {{p, 0, 1}}, 1}", "{p^7*(1 - p)^3, {{p, 0, 1}}, 1}"), ("1/1024", "1/1024")]),
    Entry::kind("BeliefTermName", "a word of this subject: Bayes' theorem, prior, credible interval", words::is_term).read(words::term).said(|e| e.as_str().unwrap_or("").into()).samples(&[("credible interval", "\"credible interval\""), ("bayes rule", "\"bayes' theorem\"")]),
    Entry::kind("BeliefWord", "such a word alone, which is then explained", words::is_alone).read(words::alone).names(words::names).samples(&[("bayes theorem", "BeliefTerm[\"bayes' theorem\"]")]).cards(&[]),
    Entry::kind("BeliefStory", "a question told as a story: bags with marbles, machines with faulty parts, mail that is spam, a coin and its flips, a test for an illness, marked fish", |e| matches!(e.head_name(), Some("WhichBag" | "WhichCause" | "BayesTheorem" | "BeliefAfterTests" | "BiasedCoin" | "FairShare" | "ShareBelief" | "NextShare" | "TankProblem" | "MarkRecapture"))).read(cause::story).only("coin&head|coin&tail|test&positive|screening&positive|scan&positive|tank&how many|serial&how many|numbered&how many|mark&how many|tag&how many|ringed&how many|bag&drawn|bag&draw|bag&drew|bag&pick|bag&taken|urn&drawn|urn&draw|urn&drew|urn&pick|box&drawn|box&draw|box&drew|box&pick|jar&dr|machine&%|factor&%|supplier&%|plant&%|others&%|other&%|rest&%|not&%|without&%|good&%|real&%|legitimate&%|normal&%|healthy&%")
        .samples(&[("Bag A has 3 red 1 blue, bag B has 1 red 3 blue. A red marble is drawn. Which bag is it from?", "WhichBag[{\"bag A\", \"bag B\"}, {{3, 4}, {1, 4}}]"), ("20% of emails are spam. 50% of spam contains free, 5% of other emails do. An email contains free, is it spam?", "BayesTheorem[1/5, 1/2, 1/20]"), ("We marked 100 fish, later caught 80 and 16 had marks. How many fish are in the lake?", "MarkRecapture[100, 80, 16]"), ("I flipped a coin 20 times and got 14 heads. How likely is it that the coin is biased?", "BiasedCoin[{14, 20}]")]).cards(&[]),
    // ---------- a share ----------
    Entry::run("ShareBelief[seen: SeenTries, prior: SharePrior = {1, 1}] -> Findings", "what is known of a share, such as the chance of heads, after some tries", Machine, share::belief).cite(PAIRS)
        .cards(&[("Before, after, and what comes next", "ShareBeliefPlot[seen, prior]")])
        .ask(&[
            "bayesian estimate of {seen}, prior {prior}", concat!("[", post!(), "]", of!(), "[(coin|a coin|my coin|coin flips|a coin flipped)] [with] {seen} [heads] [(,|;|and)] [(with|and|given|using|under|assuming)] [a] {prior} prior"), concat!("[", post!(), "]", of!(), "[(coin|a coin|my coin|coin flips)] [with] {seen} [heads] [(,|;|and)] [(with|and|given|using)] [a] prior [(of|is|=|:)] {prior}"),
            concat!("[(with|given|using)] [a] {prior} prior [(and|,|;|with|then|on|for|data|after|updated with)] [", post!(), "]", of!(), "[(coin|a coin with|data)] {seen}"), concat!("prior {prior} [(and|,|;|with|then|on|for|data|after|updated with)] [", post!(), "]", of!(), "[(coin|a coin with|data)] {seen}"),
            concat!(post!(), " (of|for|after|with|from|given|on|:|about a coin after|for a coin with|of a coin with|for the coin with|after seeing|about the coin after) {seen}"), "{seen} (bayesian|bayesian estimate|bayesian analysis|credible interval|posterior|what is the posterior|with bayes)", "(what do i know about|what can i say about|what do we know about) [(the|a|my)] (coin|share|rate|success rate|conversion rate) (after|from|with) {seen}",
        ])
        .examples(&[
            ("coin with 7 heads of 10, uniform prior", "ShareBelief[{7, 10}, {1, 1}]"), ("credible interval for 7 of 10", "ShareBelief[{7, 10}]"), ("7 heads and 3 tails with prior beta(2, 2)", "ShareBelief[{7, 10}, {2, 2}]"), ("bayesian estimate of 3 successes in 20", "ShareBelief[{3, 20}]"),
            ("BeliefValue[ShareBelief[{7, 10}], \"average\"]", "2/3"), ("BeliefValue[ShareBelief[{7, 10}], \"most likely\"]", "7/10"), ("BeliefValue[ShareBelief[{7, 10}], \"95% interval\"]", "{0.390257440427575, 0.890736556180902}"), ("BeliefValue[ShareBelief[{437, 980}], \"95% interval\"]", "{0.415065492455001, 0.477199770629442}"), ("BeliefValue[ShareBelief[{0, 20}, {1/2, 1/2}], \"average\"]", "1/42"),
            ("ShareBelief[{7, 10}, {0, 0}]", "refused"),
        ]),
    Entry::run("BeliefValue[findings: Findings, name: Text] -> Any", "one figure of such an answer: \"average\", \"95% interval\", \"B is better\"", Exact, share::value).cite("the figures are those that the answer itself gave")
        .examples(&[("BeliefValue[RateBelief[{3, Quantity[5, \"yr\"]}], \"average rate\"]", "4/5"), ("BeliefValue[ShareBelief[{7, 10}], \"P\"]", "refused has no figure")]),
    Entry::run("ShareBeliefPlot[seen: SeenTries, prior: SharePrior = {1, 1}] -> Drawing", "the curve from before, the curve after the data, and the chances for the next ten tries; the prior can be pulled", Machine, share::plot).cite(PAIRS)
        .ask(&["(plot|draw|picture of|show|graph) [the] (posterior|prior and posterior|belief) (of|for|after) {seen}"])
        .examples(&[("plot the posterior for 7 of 10", "ShareBeliefPlot[{7, 10}]"), ("Head[ShareBeliefPlot[{7, 10}, {2, 2}]]", "Drawing")]),
    Entry::run("ShareSure[seen: SeenTries, claim: ShareClaim, prior: SharePrior = {1, 1}] -> Number", "how sure it is that a share lies there: above one half, below 10%", Exact, share::sure).cite(PAIRS).cards(&[("What is known of the share", "ShareBeliefPlot[seen, prior]")])
        .ask(&[
            concat!(chance!(), " [(the|a|my)] [(true|real)] (share|rate|chance|probability|success rate|conversion rate|chance of heads|probability of heads|p) [is] {claim} (after|given|with|if i saw|if i got|from|for) {seen}"), concat!("{seen} [(,|;)] ", chance!(), " [(the|a|my)] [(true|real)] (share|rate|chance|probability|success rate|conversion rate|chance of heads|probability of heads|p) [is] {claim}"),
            concat!(chance!(), " [(the|a|my)] [(true|real)] (share|rate|chance|probability|success rate|conversion rate|chance of heads|probability of heads|p) [is] {claim} (after|given|with|from|for) {seen} [(,|and|with)] [a] {prior} prior"),
        ])
        .laws(&["ShareSure[seen, claim, prior] <= 1"])
        .examples(&[("probability that the chance of heads is above 50% after 7 of 10", "227/256"), ("ShareSure[{7, 10}, {9/20, 11/20}]", "333208258897/2560000000000"), ("how sure is it that the rate is below 10% given 0 of 30", "0.961847957552305"), ("ShareSure[{60, 100}, {1/2, 1}]", "0.976977966535329")]),
    Entry::run("BiasedCoin[seen: SeenTries, prior: SharePrior = {1, 1}] -> Findings", "how sure it is that a coin leans the way the data do, with the comparison against a fair one", Machine, share::biased).cite(PAIRS)
        .cards(&[("What is known of the share", "ShareBeliefPlot[seen, prior]"), ("Fair or not?", "FairShare[seen]")])
        .ask(&[
            concat!(chance!(), " [(the|a|my|this)] coin is (biased|unfair|loaded|not fair|rigged|biased towards heads|biased toward heads) [(,|if|when|given|after|with|for)] [i (got|get|saw|see|had)] {seen}"), concat!("[(the|a|my|this)] [coin] {seen} [(,|.|;)] ", chance!(), " [(the|my|this)] (coin|it) is (biased|unfair|loaded|not fair|rigged|biased towards heads|biased toward heads)"),
        ])
        .examples(&[("probability the coin is biased 60 heads out of 100", "BiasedCoin[{60, 100}]"), ("BeliefValue[BiasedCoin[{7, 10}], \"leans towards yes\"]", "0.88671875")]),
    Entry::run("FairShare[seen: SeenTries, fair: BeliefShare = 1/2, before: BeliefShare = 1/2] -> Findings", "the Bayes factor for a fair coin against one of unknown share, and the chance that it is fair", Machine, share::fair).cite("Wikipedia, Bayes factor, read on 27 December 2026, with 115 of 200 as its example; worked again with fractions")
        .ask(&[
            "(bayes factor|bayesian test|bayes factor test|bayesian hypothesis test) [(of|for|with|:)] [(a|the)] [(fair coin|coin|fair coin with|coin with)] {seen}", "(bayes factor|bayesian test|bayesian hypothesis test) [(of|for|with|:)] {seen} [(,|against|for|with)] [p =] {fair}", "{seen} (bayes factor|bayesian test)", "(is|bayesian test whether) [(the|a|my)] coin [is] fair [(,|with|after|given)] {seen} (bayesian|with bayes|bayes factor|by bayes)", concat!(chance!(), " [(the|a|my|this)] coin is fair [(,|if|when|given|after|with|for)] [i (got|get|saw|see|had)] {seen}"),
        ])
        .examples(&[("bayes factor for 115 of 200", "FairShare[{115, 200}]"), ("BeliefValue[FairShare[{7, 10}], \"Bayes factor\"]", "165/128"), ("BeliefValue[FairShare[{115, 200}], \"Bayes factor\"]", "1.19713433023754"), ("BeliefValue[FairShare[{100, 100}], \"chance after\"] < 10^-27", "True"), ("FairShare[{7, 10}, 1]", "refused always or never")]),
    Entry::run("NextShare[seen: SeenTries, prior: SharePrior = {1, 1}] -> Number", "the chance that the next try succeeds after these: the rule of succession", Exact, share::next).cite("Wikipedia, Rule of succession, read on 27 December 2026")
        .cards(&[("What is known of the share", "ShareBeliefPlot[seen, prior]")])
        .ask(&["(rule of succession|laplace's rule of succession|laplace rule of succession|laplace's rule|rule of succession for|succession rule) [(for|with|after|:)] {seen}", "[(what is the|what's the)] (chance|probability|odds) [(that|of)] [the] next [(one|try|flip|toss|coin|shot|time|throw|coin flip)] (succeeds|is heads|is a head|is a success|is a hit|heads|success|works|will be heads|will succeed|comes up heads) [(after|given|if|with|when i saw)] {seen}", "[(after|the last)] {seen} [(worked|succeeded|hit|won|went well)] [(,|;)] [(what is the|what's the)] (chance|probability) [(that|of)] [the] next [(one|launch|try|flip|toss|shot|time|throw)] (succeeds|is heads|is a success|is a hit|heads|success|works|will work|will succeed|will be heads)"])
        .laws(&["NextShare[seen, prior] <= 1"])
        .examples(&[("rule of succession for 7 of 10", "2/3"), ("the last 5 of 5 launches worked, what is the probability the next one works", "6/7"), ("probability the next flip is heads after 7 heads in 10 flips", "2/3"), ("NextShare[{0, 0}]", "1/2"), ("NextShare[{7, 10}, {2, 2}]", "9/14")]),
    Entry::run("NextTries[seen: SeenTries, count: ComingCount, next: Integer, prior: SharePrior = {1, 1}] -> Number", "the chance of so many successes in the next tries, after these", Exact, share::next_tries).cite(PAIRS)
        .cards(&[("What is known of the share", "ShareBeliefPlot[seen, prior]")])
        .ask(&["[(what is the|what's the)] (chance|probability) [(that|of)] {count} of the next {next} [(tries|flips|tosses|shots|are heads|succeed|flips are heads|tries succeed)] [(succeed|are heads)] (after|given|if|with) {seen}", "[after] {seen} [(,|;|what is the)] (chance|probability) [(that|of)] {count} of the next {next} [(tries|flips|tosses|shots)] [(succeed|are heads|work)]"])
        .examples(&[("chance that at least 2 of the next 3 succeed after 7 of 10", "66/91"), ("NextTries[{7, 10}, \"all\", 3]", "30/91"), ("NextTries[{7, 10}, {0, 0}, 1]", "1/3"), ("NextTries[{7, 10}, {4, 4}, 3]", "refused no 4 can")]),
    // ---------- which is better ----------
    Entry::run("BetterShare[pair: TwoSeen, prior: SharePrior = {1, 1}] -> Findings", "how sure it is that B is better than A, or A than B", Machine, share::better).cite(MPMATH)
        .cards(&[("The two curves", "BetterSharePlot[pair, prior]")])
        .ask(&[
            concat!(chance!(), " (a is better than b|b is better than a|a beats b|b beats a|b is really better|b is better|a is better|one is better than the other|version b is better than version a|version b is better|variant b is better) [(,|:|;|with|given|if|for|when)] {pair}"), concat!("{pair} [(,|:|;|.)] ", chance!(), " (a is better than b|b is better than a|a beats b|b beats a|b is really better|b is better|a is better|one is better than the other|version b is better|it is better)"),
            "(bayesian a/b test|bayesian ab test|bayesian a/b-test|bayesian split test|bayesian comparison|bayes a/b test|bayesian comparison of two shares) [(of|for|:|with|,)] {pair}", concat!(chance!(), " (a is better than b|b is better than a|a beats b|b beats a|b is better|a is better) [(,|:|;|with|given|if|for)] {pair} [(,|and|with)] [(with|a)] [a] {prior} prior"), "is b better than a {pair} (bayesian|with bayes)", "{pair} (bayesian|how sure is it that b is better|which is better bayesian)",
        ])
        .examples(&[
            ("how sure is it that A is better than B, 12 of 100 against 18 of 110", "BetterShare[{{12, 100}, {18, 110}}]"), ("probability that B beats A: 200 of 5000 vs 250 of 5000", "BetterShare[{{200, 5000}, {250, 5000}}]"), ("bayesian ab test a: 12/100, b: 18/110", "BetterShare[{{12, 100}, {18, 110}}]"),
            ("BeliefValue[BetterShare[{{12, 100}, {18, 110}}], \"B is better\"]", "0.811119820566831"), ("BeliefValue[BetterShare[{{1, 1}, {0, 1}}], \"A is better\"]", "0.833333333333333"), ("BeliefValue[BetterShare[{{200, 5000}, {250, 5000}}], \"B is better\"]", "0.992052407200175"), ("BeliefValue[BetterShare[{{5, 5}, {5, 5}}], \"B is better\"]", "0.5"),
        ]),
    Entry::run("BetterSharePlot[pair: TwoSeen, prior: SharePrior = {1, 1}] -> Drawing", "what is known of A and of B as two curves; the prior can be pulled", Machine, share::better_plot).cite(MPMATH).examples(&[("Head[BetterSharePlot[{{12, 100}, {18, 110}}]]", "Drawing"), ("BetterSharePlot[{{12, 100}, {18, 110}}]", "BetterSharePlot[{{12, 100}, {18, 110}}]")]),
    Entry::run("LargerValue[first: NearValue, second: NearValue] -> Number", "how sure it is that the first of two measured values is the larger one", Machine, amount::larger).cite("the difference of two independent bell curves is one; compared with mpmath")
        .ask(&[concat!(chance!(), " {first} is (larger than|greater than|bigger than|more than|above|higher than|really larger than|really greater than) {second}"), "(is|how sure is) {first} (larger than|greater than|bigger than|more than|higher than|really larger than) {second}"])
        .laws(&["LargerValue[first, second] <= 1"])
        .examples(&[("how sure is it that 5.2 ± 0.3 is larger than 4.8 ± 0.4", "0.788144601416603"), ("LargerValue[{1, 1}, {1, 2}]", "0.5")]),
    Entry::run("BetterAverage[first: BeliefValues, second: BeliefValues] -> Findings", "how sure it is that one group has the larger average, from the values of both", Machine, amount::better).cite(MPMATH)
        .ask(&[concat!(chance!(), " [the] (average|mean) of {first} is (larger|greater|higher|bigger) than [(the average of|the mean of|that of)] {second}"), "bayesian (t test|t-test|comparison of averages|comparison of means) [(of|for|:|with)] {first} (and|vs|versus|against) {second}"])
        .examples(&[("bayesian t test 5, 7, 8 and 9, 10, 12", "BetterAverage[{5, 7, 8}, {9, 10, 12}]"), ("BeliefValue[BetterAverage[{5, 7, 8}, {9, 10, 12}], \"second is larger\"]", "0.940728543425804"), ("BetterAverage[{5, 5}, {1, 2}]", "refused values are the same")]),
    // ---------- Bayes' theorem ----------
    Entry::run("BayesTheorem[a: BeliefShare, hit: BeliefShare, other: BeliefShare] -> Number", "P(A | B) from P(A), P(B | A) and P(B | not A)", Exact, cause::theorem).cite(BAYES)
        .cards(&[("Before and after", "WhichCausePlot[{a, 1 - a}, {hit, other}, {\"A\", \"not A\"}]")])
        .ask(&[
            "(bayes theorem|bayes' theorem|bayes rule|bayes) [(,|:|with|for)] prior {a} [(,|and|;)] likelihood {hit} [(,|and|;)] (false positive rate|likelihood if not|false alarm rate|otherwise|likelihood without) {other}",
        ])
        .laws(&["BayesTheorem[a, a, a] === a || a === 0"])
        .examples(&[("BayesTheorem[1/100, 9/10, 1/20]", "2/13"), ("bayes theorem prior 0.2 likelihood 0.5 false positive rate 0.05", "5/7"), ("BayesTheorem[1/200, 99/100, 1/100]", "99/298"), ("BayesTheorem[0, 1, 0]", "refused B never happens")]),
    Entry::run("BayesInverse[hit: BeliefShare, a: BeliefShare, b: BeliefShare] -> Number", "P(A | B) from P(B | A), P(A) and P(B)", Exact, cause::inverse).cite(BAYES)
        .examples(&[("BayesInverse[3/4, 2/5, 1/2]", "3/5"), ("BayesInverse[9/10, 1/2, 1/10]", "refused contradict each other"), ("BayesInverse[1/2, 1/2, 0]", "refused never happens")]),
    Entry::kind("BayesLetters", "P(A) = 0.01, P(B|A) = 0.9, P(B|not A) = 0.05 or P(B) = 0.06, typed with P", |e| matches!(e.head_name(), Some("BayesTheorem" | "BayesInverse"))).read(cause::letters).only("p(&)&=").samples(&[("P(A) = 0.01, P(B|A) = 0.9, P(B|not A) = 0.05", "BayesTheorem[1/100, 9/10, 1/20]"), ("P(B|A) = 0.75, P(A) = 0.4, P(B) = 0.5, find P(A|B)", "BayesInverse[3/4, 2/5, 1/2]")]).cards(&[]),
    Entry::run("WhichCause[before: BeliefShares, hits: BeliefShares, names: List = {}] -> List", "which of several explanations is behind what was seen: chances before, and how often each leads to it", Exact, cause::which).cite(BAYES)
        .cards(&[("Before and after", "WhichCausePlot[before, hits, names]")])
        .ask(&["(priors|prior|prior probabilities) [(of|:)] {before} [(,|and|;|with)] (likelihoods|likelihood|probabilities of the data) [(of|:)] {hits}", "(posterior|posterior probabilities|bayes table|bayesian update) [(for|with|of)] (priors|prior) {before} [(,|and|;|with)] (likelihoods|likelihood) {hits}"])
        .examples(&[("priors 50%, 30%, 20% likelihoods 1%, 2%, 3%", "{\"number 1\" -> 5/17, \"number 2\" -> 6/17, \"number 3\" -> 6/17}"), ("WhichCause[{1/5, 3/10, 1/2}, {1/20, 3/100, 1/100}, {\"A\", \"B\", \"C\"}]", "{\"A\" -> 5/12, \"B\" -> 3/8, \"C\" -> 5/24}"), ("WhichCause[{1/2, 1/4}, {1/10, 1/5}]", "refused add up to 100%"), ("WhichCause[{1/2, 1/2}, {0, 0}]", "refused None of these")]),
    Entry::run("WhichCausePlot[before: BeliefShares, hits: BeliefShares, names: List = {}] -> Drawing", "the chances of the explanations before and after, as bars", Exact, cause::which_plot).cite(BAYES).examples(&[("Head[WhichCausePlot[{1/2, 1/2}, {1/10, 3/10}, {\"A\", \"B\"}]]", "Drawing"), ("WhichCausePlot[{1/2, 1/2}, {1/10, 3/10}, {\"A\", \"B\"}]", "WhichCausePlot[{1/2, 1/2}, {1/10, 3/10}, {\"A\", \"B\"}]")]),
    Entry::run("WhichBag[names: List, counts: List] -> List", "from which of some bags something was drawn: how many of that colour and how many together are in each", Exact, cause::bags).cite(BAYES)
        .examples(&[("Bag A has 3 red 1 blue, bag B has 1 red 3 blue. A red marble is drawn. Which bag is it from?", "{\"bag A\" -> 3/4, \"bag B\" -> 1/4}"), ("WhichBag[{\"bag A\", \"bag B\"}, {{3, 4}, {1, 4}}]", "{\"bag A\" -> 3/4, \"bag B\" -> 1/4}")]),
    Entry::run("BayesOdds[before: BeliefShare, factor: BeliefFactor] -> Number", "a chance moved by a Bayes factor or a likelihood ratio", Exact, cause::odds).cite(BAYES)
        .ask(&["(prior|prior probability|chance before|pretest probability|pre-test probability) [(of|is|=)] {before} [(,|and|with|;)] [a] (bayes factor|likelihood ratio|lr) [(of|is|=)] {factor}", "(bayes factor|likelihood ratio|lr) [(of|is|=)] {factor} [(,|and|with|;)] [a] (prior|prior probability|chance before|pretest probability|pre-test probability) [(of|is|=)] {before}"])
        .laws(&["BayesOdds[before, 1] === before"])
        .examples(&[("prior 10% bayes factor 9", "1/2"), ("likelihood ratio 18 and prior 1%", "2/13"), ("BayesOdds[1, 0]", "refused cannot be moved")]),
    // ---------- one test after the other ----------
    Entry::run("BeliefAfterTests[before: BeliefShare, finds: BeliefShare, clears: BeliefShare, results: TestAnswers] -> List", "the chance after each of several tests, from how common something is and how well the test finds and clears", Exact, cause::tests).cite(BAYES)
        .ask(&[
            concat!("[(chance|probability|chance of being ill|probability of disease|probability of having it|what is the chance of being ill|update)] [(after|with|given)] {results} [in a row] & [(,|and|with|;|:|if|at)] [the] ", prevalence!(), " [(is|of|=)] {before} & [(,|and|with|;)] [the] sensitivity [(is|of|=)] {finds} & [(,|and|with|;)] [the] specificity [(is|of|=)] {clears}"),
            concat!("[(chance|probability|chance of being ill|probability of disease|probability of having it|update)] [(after|with|given)] {results} [in a row] & [(,|and|with|;|if|at)] [the] {before} ", prevalence!(), " & [(,|and|with|;)] [the] {finds} sensitivity & [(,|and|with|;)] [the] {clears} specificity"),
        ])
        .examples(&[("two positive tests in a row 1% prevalence 90% sensitivity 91% specificity", "{\"before any test\" -> 1/100, \"after test 1, positive\" -> 10/109, \"after test 2, positive\" -> 100/199}"), ("positive then negative, prevalence 10%, sensitivity 80%, specificity 90%", "{\"before any test\" -> 1/10, \"after test 1, positive\" -> 8/17, \"after test 2, negative\" -> 16/97}"), ("BeliefAfterTests[1/10, 1, 1, {\"positive\", \"negative\"}]", "refused can never be negative")]),
    Entry::planned("BeliefTestNumbers[results: TestAnswers] -> Any", "For this three numbers are needed: how common it is, how much the test finds and how much it clears. For example: two positive tests, prevalence 1%, sensitivity 90%, specificity 91%")
        .ask(&["(how sure am i|how likely am i ill|what does it mean|chance of being ill|probability of being ill|am i ill) (after|with|if i have|if i had) {results}"]),
    // ---------- amounts ----------
    Entry::run("NormalUpdate[before: NearValue, measured: NearValue] -> Findings", "a value that was believed before and a measured one put together, each by how sharp it is", Machine, amount::combine).cite(PAIRS)
        .ask(&["prior {before} [(,|and|;|then)] (measured|measurement|data|observed|observation|a measurement of|measured as|new measurement) {measured}", "(update|combine|bayesian update of) [(the|a|my)] [(prior|estimate|guess|old value|belief)] {before} with [(the|a)] [(measurement|measurement of|measured value|data|observation)] {measured}", "(believed|expected) {before} [(,|and|;)] measured {measured}"])
        .examples(&[("prior 100 ± 15, measured 120 ± 5", "NormalUpdate[{100, 15}, {120, 5}]"), ("BeliefValue[NormalUpdate[{100, 15}, {120, 5}], \"average\"]", "118"), ("BeliefValue[NormalUpdate[{100, 15}, {120, 5}], \"standard deviation\"]", "4.74341649025257")]),
    Entry::run("AverageBelief[values: BeliefValues] -> Findings", "where the true average behind some values lies", Machine, amount::average).cite(MPMATH)
        .ask(&["(bayesian mean|bayesian average|credible interval for the mean|credible interval of the mean|credible interval for the average|posterior of the mean|posterior mean) (of|for|) {values}"])
        .examples(&[("credible interval for the mean of 5, 7, 8, 9", "AverageBelief[{5, 7, 8, 9}]"), ("BeliefValue[AverageBelief[{5, 7, 8, 9}], \"95% interval\"]", "{4.53246911620398, 9.96753088379602}"), ("AverageBelief[{3, 3}]", "refused values are the same")]),
    Entry::run("RateBelief[events: SeenEvents] -> Findings", "how often something happens, from how many in how much time, and the chance of none next", Machine, amount::rate).cite(PAIRS)
        .ask(&["(bayesian rate|posterior rate|rate|true rate|how often|credible interval for the rate|what is known of the rate) (of|for|after|from|with|given) {events}", "{events} [(,|;)] (how high can the rate be|how high may the rate be|true rate|chance of none next year|chance of none in the next year|chance of none next month|how many next year|how likely is none next year|what is the true rate|posterior|bayesian)"])
        .examples(&[("3 accidents in 5 years, chance of none next year", "RateBelief[{3, Quantity[5, \"yr\"]}]"), ("BeliefValue[RateBelief[{3, Quantity[5, \"yr\"]}], \"chance of none in the next year\"]", "625/1296"), ("BeliefValue[RateBelief[{3, Quantity[5, \"yr\"]}], \"95% interval\"]", "{0.217973074725265, 1.75345461394847}"), ("BeliefValue[RateBelief[{0, Quantity[100, \"d\"]}], \"95% below\"]", "0.0299573227355399")]),
    Entry::run("TankProblem[largest: Integer, seen: Integer] -> Findings", "how many numbered things there are, from the largest number among a few of them: the German tank problem", Machine, amount::tanks).cite("Wikipedia, German tank problem, read on 27 December 2026, with 19, 40, 42 and 60 as its example; added up again in Python")
        .ask(&["(german tank problem|tank problem) [(with|for|,|:)] {seen} (seen|captured|tanks|found|serial numbers|numbers|samples|observations) [(,|and|;)] [the] (largest|maximum|max|highest|biggest) [(number|serial number|one)] [(is|of|=)] {largest}", "(german tank problem|tank problem) [(with|for|,|:)] [the] (largest|maximum|max|highest|biggest) [(number|serial number|one)] [(is|of|=)] {largest} [(,|and|;|of|from|among)] {seen} [(seen|captured|tanks|found|serial numbers|numbers|samples|observations)]"])
        .examples(&[("german tank problem 4 seen, largest 60", "TankProblem[60, 4]"), ("BeliefValue[TankProblem[60, 4], \"average\"]", "177/2"), ("BeliefValue[TankProblem[60, 4], \"half of the chance up to\"]", "75"), ("BeliefValue[TankProblem[60, 4], \"usual estimate m + m/k - 1\"]", "74"), ("TankProblem[60, 1]", "refused Two or more")]),
    Entry::means("GermanTanks[] -> Any", "the example that the problem is always told with: 19, 40, 42 and 60 were seen", "TankProblem[60, 4]").taken("The usual example is taken: four tanks with the numbers 19, 40, 42 and 60.")
        .ask(&["(german tank problem|the german tank problem|tank problem statistics)"]).examples(&[("german tank problem", "TankProblem[60, 4]")]),
    Entry::run("MarkRecapture[marked: Integer, caught: Integer, again: Integer] -> Findings", "how many animals there are, from marked ones that are caught again", Machine, amount::recapture).cite(MPMATH)
        .ask(&["[(mark and recapture|capture recapture|capture-recapture|mark recapture|mark-recapture|lincoln petersen|lincoln-petersen|lincoln index)] [(with|for|:|,)] {marked} [(fish|animals|birds|frogs|of them)] marked [(,|and|;|then)] {caught} [(fish|animals|birds|frogs)] (caught|recaptured|captured|caught later|in the second catch|in the second sample) [(,|and|;|of which|of them|with)] {again} [(of them|of these)] (marked|with a mark|with marks|with tags|tagged|have a mark|had marks|were marked|had a mark|are marked|recaptured|with mark)"])
        .examples(&[("capture recapture 50 marked, 40 caught, 10 with a mark", "MarkRecapture[50, 40, 10]"), ("BeliefValue[MarkRecapture[50, 40, 10], \"most likely\"]", "199"), ("BeliefValue[MarkRecapture[50, 40, 10], \"simple estimate, marked times caught by marked again\"]", "200"), ("MarkRecapture[50, 40, 45]", "refused part of the marked"), ("MarkRecapture[50, 40, 1]", "refused catch more")]),
    // ---------- models of one's own ----------
    Entry::run("Posterior[likelihood: Formula, unknowns: BeliefUnknowns, prior: Formula = 1] -> Findings", "what is known of one to three unknowns, from a formula for how well they fit the data and one for what was believed before", Machine, own::posterior).cite("the whole, the averages and the intervals were compared with closed forms and with mpmath")
        .cards(&[("As curves", "PosteriorPlot[likelihood, unknowns, prior]")])
        .ask(&["(posterior|bayesian posterior|bayes) [(of|for|with|from|:)] [the] likelihood {likelihood} [(,|and|with|where|for|;)] {unknowns}", "(posterior|bayesian posterior|bayes) [(of|for|with|from|:)] [the] likelihood {likelihood} [(,|and|;)] prior {prior} [(,|and|with|where|for|;)] {unknowns}", "(posterior|bayesian posterior|bayes) [(of|for|with|from|:)] [the] likelihood {likelihood} [(,|and|with|where|for|;)] {unknowns} [(,|and|;)] [with] prior {prior}"])
        .examples(&[
            ("posterior for likelihood p^7 (1-p)^3, p from 0 to 1", "Posterior[p^7*(1 - p)^3, {{p, 0, 1}}]"), ("posterior for likelihood p^7 (1-p)^3, p from 0 to 1, prior 6 p (1-p)", "Posterior[p^7*(1 - p)^3, {{p, 0, 1}}, 6*p*(1 - p)]"),
            ("BeliefValue[Posterior[p^7 (1 - p)^3, {{p, 0, 1}}], \"average of p\"]", "0.666666666666667"), ("BeliefValue[Posterior[p^7 (1 - p)^3, {{p, 0, 1}}], \"whole weight\"]", "0.000757575757575758"),
            ("BeliefValue[Posterior[1/(n (n - 1) (n - 2) (n - 3)), {{n, 60, 100000, 1}}], \"middle of n\"]", "75"), ("BeliefValue[Posterior[E^(-(m - 3)^2/(2 s^2))/s^3, {{m, -Infinity, Infinity}, {s, 1, 2}}], \"average of m\"]", "3.0"), ("BeliefValue[Posterior[E^(-x), {{x, 0, Infinity}}], \"average of x\"]", "1.0"),
            ("Posterior[p - 1/2, {{p, 0, 1}}]", "refused negative"), ("Posterior[1/x, {{x, 1, Infinity}}]", "refused does not settle"), ("Posterior[a p, {{p, 0, 1}}]", "refused a has no number"), ("Posterior[p, {{p, 0, 1}, {p, 0, 1}}]", "refused"),
        ]),
    Entry::run("PosteriorPlot[likelihood: Formula, unknowns: BeliefUnknowns, prior: Formula = 1] -> Drawing", "one curve for what is known of each unknown", Machine, own::plot).cite(MPMATH).examples(&[("Head[PosteriorPlot[p^7 (1 - p)^3, {{p, 0, 1}}]]", "Drawing"), ("PosteriorPlot[p, {{p, 0, 1}}]", "PosteriorPlot[p, {{p, 0, 1}}]"), ("Head[PosteriorPlot[1/n^2, {{n, 1, 30, 1}}, n]]", "Drawing")]),
    Entry::run("ModelEvidence[likelihood: Formula, unknowns: BeliefUnknowns, prior: Formula = 1] -> Number", "how often a model leads to such data, averaged over what it believed before", Machine, own::evidence).cite(MPMATH).examples(&[("ModelEvidence[120 p^7 (1 - p)^3, {{p, 0, 1}}]", "0.0909090909090909"), ("ModelEvidence[p, {{p, 0, 1}}, 2 p]", "0.666666666666667")]),
    Entry::run("ModelBayesFactor[first: BeliefModel, second: BeliefModel] -> Number", "how many times better one model of one's own leads to the data than another", Machine, own::compare).cite(MPMATH).examples(&[("ModelBayesFactor[120/1024, {120 p^7 (1 - p)^3, {{p, 0, 1}}}]", "1.2890625"), ("ModelBayesFactor[1/2, {0 p, {{p, 0, 1}}}]", "refused fits")]),
    // ---------- words ----------
    Entry::run("BeliefTerm[term: BeliefTermName] -> Text", "a word of this subject in plain sentences: prior, posterior, credible interval", Exact, words::explain).cite("the definitions of any textbook; the numbers in the examples are worked out by the entries of this area")
        .ask(&["what is a {term}", "(what is|what are|what's|whats|explain|define|meaning of|definition of|how do i use|tell me about) [(a|an|the)] {term} [(in simple words|simply|in plain words|in simple terms)]", "(what does|how does) [(a|an|the)] {term} (mean|work|do|say)", "{term} (explained|definition|meaning|explanation|in simple words|simply explained)"])
        .examples(&[("explain bayes theorem", "BeliefTerm[\"bayes' theorem\"]"), ("StringContainsQ[BeliefTerm[\"credible interval\"], \"95%\"]", "True")]),
    // ---------- names of steps ----------
    Entry::rule("BayesBoth", "A happens, and B with it: multiply", "a_", "a").hint("How often do both happen together?"),
    Entry::rule("BayesOther", "B also happens where A is false", "a_", "a").hint("In what other way can B come about?"),
    Entry::rule("BayesShare", "of all cases with B, take the part that has A", "a_", "a").hint("Only cases with B are left. How many of them have A?"),
    Entry::rule("TestAfterTest", "the chance after one test is the beginning for the next", "a_", "a").hint("What was known after the test before?"),
    // ---------- later ----------
    Entry::planned("TriesStillNeeded[seen: SeenTries] -> Any", "How many more tries would make it sure is not there yet. The area trials plans a comparison before it begins: sample size for 10% against 12%").ask(&["how many more (tries|flips|visitors|tests) do i need (after|with) {seen}"]),
    Entry::planned("LevelModel[data: List] -> Any", "Models with levels, where every group has its own share and all groups have something in common, are not there yet. One share, two shares and models of your own with up to three unknowns are").ask(&["(hierarchical|multilevel) [bayesian] model [(of|for|with)] {data}"]),
    Entry::planned("ModelCheck[likelihood: Formula] -> Any", "Checking a model against data that it makes itself is not there yet. Two models can be compared with ModelBayesFactor").ask(&["posterior predictive check (of|for) {likelihood}"]),
]);
