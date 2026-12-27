# Values over time, chances from step to step, and waiting lines

For everybody who writes something down month by month, plans a counter or a hotline, or finds a cubit in an old book. Type the values as they are; a question mark is a gap.

## What do the values do

```ask
3 month moving average of 120, 135, 128, 150, 149
```

```ask
month over month growth 100, 120, 90
```

Values may have a time, a gap or a unit: `growth rates of 2020: 50, 2021: 60, 2022: 75`, `rolling average of 12, 15, ?, 18, 20 over 3 days`. A gap is left out and never counted as 0. `fill the gaps in 12, 15, ?, 21` puts guesses in and says that they are guesses.

- MovingTable
- MovingPicture
- SeriesChanges
- SeriesOverview
- GapGuess
- FillGaps
- SeriesWindowOf

## Trend and season

```ask
is there a trend in 5, 7, 6, 9, 11, 10, 13
```

```ask
quarterly seasonal pattern of 10, 14, 8, 25, 12, 15, 9, 28
```

The test for a trend asks how often an order made by chance looks like this. Values that depend on the one before make it say yes too easily, and the answer says so.

- TrendTest
- TrendPicture
- SeasonalPattern
- SeasonalTable
- SeasonalPicture
- LikenessTable
- SeriesLikeness

## Going on like this

```ask
forecast the next 3 values of 12, 15, 14, 18, 21, 19, 24, 26
```

A forecast is no knowledge. It draws the past further by a simple rule, and its range holds only if things go on as they did. The rule is named in the answer, and you can choose another one: line, last value, mean, drift, smoothing, smoothing with trend, last season. How each rule did in the past shows `which forecasting method works best for 5, 7, 6, 9, 11, 10, 13`.

- SeriesForecast
- ForecastPicture
- ForecastContest

## From state to state

If only the present state decides what comes next, and always with the same chances, that is a Markov chain. Say it in words or as a table with one row for each state:

```ask
steady state if sunny to rainy 0.1, rainy to sunny 0.5
```

```ask
steady state of the markov chain 0.5 0.25 0.25; 0.5 0 0.5; 0.25 0.25 0.5
```

Everything is solved in fractions. If the end depends on the beginning, there is no steady state, and the answer names the groups in which the chain can end.

- MarkovSteadyState
- MarkovAfter
- MarkovStepsTo
- MarkovEnds
- MarkovProperties
- MarkovPicture
- MarkovFromPath
- GamblersRuin

## Waiting lines

```ask
queue with 10 customers an hour and 4 minutes each
```

```ask
how many checkouts do i need for 30 customers an hour, each takes 5 minutes
```

These formulas hold in the long run, if people come at random and nobody gives up. If more come than can be served, there is no mean waiting time, and Quod says how many desks it takes at least.

- QueueFigures
- QueueStaff
- QueueDesks
- QueueServers
- QueueWaitingTime
- QueueWaitChance
- QueueAnyService
- QueueWithRoom
- QueuePicture
- LittlesLaw
- ErlangB
- ErlangC
- ErlangLines

To watch a line grow and shrink, ask for `simulate a queue with 3 checkouts`.

## Measures of former times

```ask
how long is a cubit
```

```ask
how long was a roman mile
```

A cubit was not one length. Without a country you get all of them, each with its time. The figures are those of the Encyclopaedia Britannica of 1911, and old rules and weights differ among each other, so none of them is sure to the last digit.

- OldUnit
- OldUnitTable

## Not there yet

- ARIMA models, and equations with chance in them.
- Advice about shares and money. No rule here can see a price that is to come.
