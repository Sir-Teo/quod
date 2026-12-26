# Models with several causes

For everybody with a table who wants to know what goes along with what: does the price depend on the size, on the city, or on both?

Paste a table and write the question above or below it.

## A number

```ask
does price depend on size and city
size,city,price
50,Oslo,210
60,Rome,190
70,Oslo,275
80,Rome,262
90,Oslo,350
100,Rome,330
55,Oslo,228
75,Rome,240
85,Oslo,341
95,Rome,300
```

Each figure is meant with the other causes staying the same. For words such as cities one group is the reference, and the answer says which. `with Rome as reference` chooses another. `predict price for size 80 and city Rome` asks for one value, with its range.

- ModelQuestion
- LinearModelFit
- ModelPredict
- ModelCoefficients
- ModelPicture
- ModelRests
- ModelChecks
- CompareModels
- DesignMatrix

Rows in which something is missing are left out, counted and named. The share that a model explains is no proof of a cause.

## Yes or no, and counts

`logistic regression of churn on age and plan`, `odds ratio of smoking for disease`, `poisson regression of accidents on speed`. The figures with × are factors. If a cause tells the outcome without a mistake, there is no finite factor, and the answer names that cause.

- LogitModelFit
- PoissonModelFit

Two groups need no table:

```ask
odds ratio 20 of 100 and 10 of 100
```

- OddsRatio
- RelativeRisk

## Groups

`anova of yield by field and water`, `tukey test of yield by field`.

- AnovaTable
- TwoWayAnovaTest
- TukeyTest
- StudentizedRange

## How long until it happens

A table needs a column with the time and one that says whether the event happened. Then ask `survival curves by group`, `log-rank test by group` or `cox regression with age and group`. Typed times work too, with a + where it had not happened yet:

```ask
survival curve of 6, 6, 6+, 7, 10+, 13, 16
```

- SurvivalModelFit
- SurvivalPicture
- SurvivalSteps
- SurvivalAt
- LogRankTest
- CoxModelFit

## The words

`what is an odds ratio`, `what is a confounder`, `which regression model should i use`.

- ModelTerm
- ModelGuide

Questions about illness get the statistics of the numbers and never advice. For that ask a doctor.

## Not there yet

- Rows that belong together, such as several measurements of one person (mixed models).
- Errors that hold without equal scatter, and weights of a survey.
- Several kinds of events that exclude each other.
