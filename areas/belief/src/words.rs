//! The words of this subject, each in a few plain sentences with a question to try.
use crate::read::s;
use quod_area::{fold, Cx, No, Out, R};
use quod_expr::Expr;

/// Names that people use, and what is said.
const TERMS: &[(&str, &str)] = &[
    ("bayes' theorem|bayes theorem|bayes rule|bayes' rule|bayes formula|bayes law|bayesian updating|bayes", "Bayes' theorem says how to change your mind by the right amount. Take how likely each explanation was before, multiply by how well it leads to what you saw, and make the total 100% again. As a formula: P(A|B) = P(B|A) P(A) / P(B). Try: P(A) = 0.01, P(B|A) = 0.9, P(B|not A) = 0.05"),
    ("prior|prior distribution|prior probability|bayesian prior|prior belief|priors", "The prior is what was believed before the data came: a chance for every possible value. It has to be said openly, because the answer depends on it, and with much data it depends on it less and less. Try: coin with 7 heads of 10, prior beta(20, 20)"),
    ("posterior|posterior distribution|posterior probability|bayesian posterior", "The posterior is what is known after the data: the prior, with every value weighted by how well it fits what was seen. It is the prior for the next data. Try: coin with 7 heads of 10, uniform prior"),
    ("likelihood function|bayesian likelihood|likelihood in statistics", "The likelihood says how well each possible value fits the data: the chance of just these data if that value were true. It is no chance of the value itself, and it need not add up to 1. For 7 heads in 10 flips it is p^7 (1 - p)^3, highest at p = 0.7"),
    ("credible interval|bayesian interval|bayesian confidence interval", "A 95% credible interval holds the true value with a chance of 95%, given the data and what was believed before. That is what many people think a confidence interval says; a confidence interval says that the method hits the true value in 95 of 100 studies. Try: credible interval for 7 of 10"),
    ("bayes factor|bayes factors", "A Bayes factor says how many times better one explanation leads to the data than another one. Odds before times this factor are the odds after. Try: bayes factor for 60 heads in 100 flips"),
    ("conjugate prior|conjugate priors", "A prior is conjugate if the posterior is a curve of the same family, so that updating is only adding numbers. For a share it is the beta curve: beta(a, b) and then k yes and m no give beta(a + k, b + m). For a rate it is the gamma curve, for an average with a known spread the bell curve"),
    ("credible or confidence interval|difference between a credible interval and a confidence interval|difference between credible and confidence interval|difference between credible interval and confidence interval|difference between a confidence interval and a credible interval|difference between confidence interval and credible interval|credible interval vs confidence interval|confidence interval vs credible interval", "A 95% credible interval holds the true value with a chance of 95%, given these data and what was believed before. A 95% confidence interval comes from a method that catches the true value in 95 of 100 such studies, and says no chance for this one. With many data and a flat prior the two are nearly the same numbers. Try: credible interval for 7 of 10"),
    ("choosing a prior|how to choose a prior|how do i choose a prior|which prior should i use|why does the prior matter|does the prior matter", "With few data the prior has a say in the answer, with many data hardly any. Take a flat one if nothing is known, one like beta(20, 20) if a share near one half is likely, and try two that differ: if the answer stays the same, the prior does not matter. Try: coin with 7 heads of 10, prior beta(20, 20)"),
    ("base rate fallacy|base rate neglect|prosecutor's fallacy|prosecutors fallacy", "The mistake is to forget how rare something is. A test that errs seldom still gives mostly false alarms when almost nobody has what it looks for. In the same way a chance of 1 in 10,000 for a match by accident is no chance of 1 in 10,000 for innocence. Try: P(A) = 0.001, P(B|A) = 0.99, P(B|not A) = 0.01"),
    ("bayesian statistics|bayesian inference|bayesian|bayesian approach|bayesian probability|bayesian vs frequentist|frequentist vs bayesian|bayesian versus frequentist", "In Bayesian statistics a chance says how sure one can be of something, given what is known. So one may ask how likely it is that A is better than B, and the answer needs a belief from before. In the other school, the frequentist one, a chance is how often something happens in the long run, and one asks how unusual the data would be if there were no difference. Try: how sure is it that A is better than B, 12 of 100 against 18 of 110"),
    ("uniform prior|flat prior|uninformative prior|noninformative prior|non-informative prior", "A uniform prior takes every value of the range as equally likely before the data. It sounds like knowing nothing, but it does say something: a share that is equally likely everywhere has a square that is not"),
    ("jeffreys prior|jeffreys' prior|jeffrey's prior", "The prior of Jeffreys is made from the model so that it says the same whether one asks for a share or, say, for its square. For a share it is beta(1/2, 1/2), which gives the ends near 0 and 1 a little more weight than the uniform one. Try: coin with 7 heads of 10, jeffreys prior"),
    ("rule of succession|laplace's rule of succession|laplace rule of succession|laplace's rule", "After k successes in n tries the next one succeeds with the chance (k + 1)/(n + 2), if every share was equally likely before. So one success in one try gives 2/3 and not certainty. Try: rule of succession for 7 of 10"),
    ("mcmc|markov chain monte carlo|metropolis algorithm|metropolis-hastings|posterior sampling", "Where a posterior is too complicated to add up, one walks through the possible values at random, in such a way that each is visited as often as it is likely. The visits are then a picture of the posterior. It is only as good as the walk: several walks from different places have to agree. Quod does this last, after sums and integrals, and calls the result sampled"),
    ("updating after a second test|update after a second test|second test|sequential updating|updating beliefs", "The answer after the first test is the beginning for the second. If 1% are ill and the test finds 90% and clears 91%, one positive result means about 9%, and a second one about 50%, if the tests err independently of each other. Try: two positive tests, prevalence 1%, sensitivity 90%, specificity 91%"),
];
fn key(t: &str) -> &str {
    t.split('|').next().unwrap_or(t)
}
pub fn names(f: &mut dyn FnMut(&str)) {
    TERMS.iter().flat_map(|t| t.0.split('|')).for_each(f);
}
pub fn term(t: &str) -> Option<Expr> {
    let t = fold(t.trim().trim_end_matches(['?', '.'])).replace('\u{2019}', "'");
    let t = t.trim_start_matches("a ").trim_start_matches("an ").trim_start_matches("the ").trim_end_matches(" in statistics").trim_end_matches(" in bayesian statistics").trim();
    // On its own "prior" is also a monk, and "bayes" a man: those are left to a question that says more
    TERMS.iter().find(|x| x.0.split('|').any(|n| n == t)).map(|x| s(key(x.0)))
}
/// Typed alone: only what is a term of this subject and of nothing else.
pub fn alone(t: &str) -> Option<Expr> {
    if matches!(&fold(t.trim())[..], "prior" | "posterior" | "second test" | "priors") { return None }
    term(t).map(|w| Expr::call("BeliefTerm", vec![w]))
}
pub fn is_alone(e: &Expr) -> bool {
    e.args_of("BeliefTerm").is_some_and(|a| a.len() == 1 && is_term(&a[0]))
}
pub fn is_term(e: &Expr) -> bool {
    e.as_str().is_some_and(|t| TERMS.iter().any(|x| key(x.0) == t))
}
pub fn explain(cx: &mut Cx, a: &[Expr]) -> R {
    match a[0].as_str().and_then(|t| TERMS.iter().find(|x| key(x.0) == t)) {
        Some(t) => { cx.spend(1)?; Ok(Out::Done(s(t.1))) }
        None => cx.refuse(No::Input, "This word is not explained here"),
    }
}
