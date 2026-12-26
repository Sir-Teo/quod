# Averages and chance

For everybody with a pile of measurements. The middle, the spread, the common distributions, and whether a difference is more than luck.

## The middle and the spread

```ask
mean of 3, 5, 8, 9
```

```quod
Quartiles[{2, 4, 4, 5, 7, 9, 12}]
```

- Mean
- Median
- Commonest
- Variance
- StandardDeviation
- Quartiles
- Quantile
- InterquartileRange

## Draw it

```quod
Histogram[{1, 2, 2, 3, 3, 3, 4, 4, 5}]
```

- Histogram
- BoxWhiskerChart
- BinCounts
- BarChart

## Do two things go together?

```quod
Correlation[{1, 2, 3, 4}, {2, 4, 5, 9}]
```

- Correlation
- Covariance
- Fit
- FindFit
- LeastSquares

## Real or luck?

Four people slept 5, 6, 7 and 8 hours, and four others 6, 8, 9 and 11. Does that show a difference?

```ask
t test 5 6 7 8 and 6 8 9 11
```

Not with so few people. That does not mean that there is none. It also works with `chi square test 10 20 30` and `confidence interval mean 50 sd 5 n 30`. Three groups, counts, ranks and which test to take are in [Is it more than chance?](guide:tests).

## Counting the cases

Dice, cards, marbles and birthdays have a guide of their own: [Dice, cards and luck](guide:chance).

- Binomial
- Permutations
- BinomialDistribution
- Probability

## Curves of chance

```quod
CDF[NormalDistribution[100, 15], 130]
```

- NormalDistribution
- PoissonDistribution
- UniformDistribution
- PDF
- CDF
- InverseCDF

## Just try it

- RandomInteger
- RandomChoice
- RandomSample
- RandomVariate

Every run gives other numbers. [Chance](tutorial:chance) throws the dice ten thousand times.

Several causes at once, such as a drug and the age, are in [Models with several causes](guide:models), and values with a ± in [Measured values and their errors](guide:measuring).

## Not there yet

- Whether the numbers were taken in a fair way. No formula can see that.
