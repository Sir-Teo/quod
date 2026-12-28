# Belief and data

How data change what one thinks. Everything here begins with what was believed before, the prior, and that is said with every answer. Whoever believed something else gets another answer, and can say so.

## A share nobody knows

A coin, a conversion rate, the part of all parcels that arrive broken.

```ask
coin with 7 heads of 10, uniform prior
```

```ask
credible interval for 3 of 20
```

- ShareBelief
- ShareBeliefPlot
- ShareSure
- NextShare
- NextTries
- BeliefValue

The picture shows the curve from before, the curve after the data, and the chances for the next ten tries. Pull its sliders to see how much the prior matters: with little data a lot, with much data hardly at all.

```ask
7 heads and 3 tails with prior beta(2, 2)
```

## Which is better?

```ask
how sure is it that A is better than B, 12 of 100 against 18 of 110
```

- BetterShare
- BetterSharePlot
- BetterAverage
- LargerValue

This answers the question that people have. The area Tests answers another one: how unusual such data would be if there were no difference.

## Is the coin fair?

```ask
bayes factor for 60 heads in 100 flips
```

- FairShare
- BiasedCoin

## Bayes' theorem

```ask
P(A) = 0.01, P(B|A) = 0.9, P(B|not A) = 0.05
```

```ask
bag A has 3 red 1 blue, bag B has 1 red 3 blue. a red marble is drawn. which bag is it from?
```

- BayesTheorem
- BayesInverse
- BayesOdds
- WhichCause
- WhichCausePlot
- WhichBag

Stories are read if all chances are there and it is said of whom each of them speaks. If something is missing, the story is not understood, which is better than a guess.

## One test after the other

```ask
two positive tests, prevalence 1%, sensitivity 90%, specificity 91%
```

- BeliefAfterTests
- BeliefTestNumbers

The three numbers come from you. The sum takes for granted that the tests err independently of each other, which the same test done twice on the same sample does not. It is arithmetic for a group and no advice for a person: what a result means for somebody is a matter for a doctor.

## Amounts, rates and how many there are

```ask
prior 100 ± 15, measured 120 ± 5
```

```ask
german tank problem 4 seen, largest 60
```

- NormalUpdate
- AverageBelief
- RateBelief
- TankProblem
- MarkRecapture
- GermanTanks

## Models of your own

Write how well each value of one to three unknowns fits the data, the range of each, and what was believed before.

```ask
posterior for likelihood p^7 (1-p)^3, p from 0 to 1
```

```quod
Posterior[1/(n (n - 1) (n - 2) (n - 3)), {{n, 60, 100000, 1}}]
```

- Posterior
- PosteriorPlot
- ModelEvidence
- ModelBayesFactor

Whole numbers are added up one by one. One unknown is integrated and compared with an integral that has bounds. Two and three unknowns are added up on finer and finer grids until nothing moves any more. Only what does not settle is sampled, by four random walks with a fixed beginning; the answer then says that it was sampled, and it is refused when the walks do not agree with each other.

## Words

```ask
what is a credible interval
```

- BeliefTerm

## Not there yet

- Models with levels, where every group has its own share and all groups have something in common.
- The sampling method of Hamilton for many unknowns.
- Checking a model against data that it makes itself.
- How many more tries would make it sure.
