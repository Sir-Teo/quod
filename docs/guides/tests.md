# Is it more than chance?

For pupils, students and everybody who compares two groups, two polls or two versions of a page. Type the numbers as they are. The answer begins with a sentence and names what it takes for granted.

## Two groups

```ask
t test 5, 7, 8, 6 and 9, 10, 12, 11
```

This is Welch's t test, which allows the groups to scatter differently. If the same people were measured twice, say so: `paired t test 120, 130, 125, 140 and 115, 128, 120, 132`.

- TTest
- PairedTTest
- PooledTTest
- EffectSize
- GroupsPicture

## So many of so many

```ask
is a coin with 60 heads in 100 flips fair
```

```ask
200 of 5000 vs 250 of 5000
```

- BinomialTest
- TwoSharesTest
- TwoCountsTest

## Tables of counts

```ask
chi square test 10 20; 30 25
```

With small numbers the exact test of Fisher is the better one: `fisher exact test 8 2 1 5`.

- ChiSquareFitTest
- IndependenceTest
- FisherExactTest
- McNemarTest

## Three groups or more

```ask
anova 1,2,3; 2,4,5; 6,7,8
```

It says only that not all groups are alike. Which ones differ is the question for `pairwise t tests 1,2,3; 2,4,5; 6,7,8`.

- AnovaTest
- WelchAnovaTest
- PairwiseTests
- LeveneTest

## No bell curve

These look at the order of the values. For small groups every way to deal them out is counted, so p is exact.

```ask
mann whitney 1, 2, 4, 5 and 6, 7, 8, 9
```

- MannWhitneyTest
- SignedRankTest
- SignTest
- KruskalWallisTest
- FriedmanTest
- PermutationTest
- SpearmanRankTest

Is it a bell curve at all? `shapiro wilk test 2, 3, 5, 7, 11, 13` and a picture help to see it.

- ShapiroWilkTest
- QuantilePicture

## What p means

p is how often chance alone would give data at least as far off as yours, if there were nothing to find. It is **not** the chance that there is nothing. A small p does not make a difference large, and a large p does not prove that there is none. So look at the interval as well, which says how large the difference could be.

```ask
what is a p value
```

- ExplainTerm
- PValuePicture
- TestValue

## Which test?

```ask
which test should i use
```

- TestGuide
- CompareGroups

Choose before you look at the numbers. Whoever tries ten tests and shows the best one has fooled himself.

## Before the study

```ask
sample size to tell 10% from 12%
```

- SampleSizeForMeans
- SampleSizeForShares
- PowerOfTest

## Reading papers

```ask
t(28) = 2.20, p = .01
```

This works the p out again from the other figures. Rounding is allowed for.

- CheckReport
- CorrectPValues

Two causes at once, each group with every other, and times until something happens are in [Models with several causes](guide:models).

## Not there yet

- Whether the numbers were taken in a fair way. No formula can see that.
