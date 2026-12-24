# Averages and chance

For everybody with a pile of measurements or a pair of dice. What is there today is the middle, the spread, the common distributions and trying things out.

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

## Dice, coins and cards

```ask
roll two dice
```

```ask
three heads in 5 flips
```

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

## Not there yet

- Is a difference real or luck? Tests with a clear verdict come in a later wave.
- More kinds of cards, dice and lotteries in words: they come with the area `chance`.
