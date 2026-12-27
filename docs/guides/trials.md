# Experiments and quality

For school experiments, gardens, workshops and factories: which runs to do in which order, whether a process is steady, how many pieces to look at, and how long things last.

## Plan an experiment

```ask
plan for 3 factors at 2 levels
```

```ask
assign 20 plants to water and sugar water
```

The order is made by chance, so that nothing that changes in the course of the day can pass for an effect. It comes from a seed that the answer names: the same seed gives the same plan again, and `with seed 7` gives another one.

- FactorialPlan
- RandomAssignment
- BlockedAssignment
- BlockPlan
- LatinSquarePlan
- PlanBalance

Many factors in few runs have a price, and the plan says which effects can no longer be told apart: `fractional factorial for 7 factors in 8 runs`.

- FractionalPlan
- CurvedPlan
- PlanEffects
- EffectsPicture

## Is it still the same as before

```ask
control chart of 49.6, 47.6, 49.9, 51.3, 47.8, 51.2, 52.6, 52.4, 53.6, 52.1
```

The answer says which rule it goes by. With `by the western electric rules` runs of points count as well, which finds more and gives more false alarms. For groups that were measured together separate them with a semicolon: `xbar r chart of 5, 6, 5; 6, 7, 6; 5, 5, 7`.

- IndividualsChart
- MeansChart
- RangesChart
- CountChart
- ShareChart
- EWMAChart
- CusumChart
- ControlChartPicture
- ChartConstants
- MeansLimits
- CountLimits
- ShareLimits

## Is it good enough

```ask
cpk of 9.98, 10.02, 10.01, 9.97, 10.03, 10.00, 9.99 with limits 9.9 and 10.1
```

Stable and good enough are two things. A process can be steady and always wrong, or good today and somewhere else tomorrow. Cpk goes by the spread from one piece to the next, what the process could do; Ppk goes by the spread of all values, what it did.

- ProcessCapability
- CapabilityIndex
- CapabilityRoom
- CapabilityMeaning
- SigmaLevel
- CapabilityPicture
- GaugeStudy

## Look at a few and decide about all

```ask
sample size for a lot of 500
```

```ask
sampling plan for aql 1% and ltpd 5%
```

If no bad piece is in the sample, the lot can still have some: `i checked 30 pieces and found no defect` says how many. The answer says how many could slip through and how often. The tables of printed standards are not in here; the plans are worked out from the two risks.

- LotSample
- AcceptancePlan
- AcceptanceChance
- AcceptanceTable
- AcceptancePicture
- FaultFreeLimit
- DefectsPerMillion

## How long will it last

```ask
mtbf with 2 failures in 800 hours
```

```ask
reliability of 0.9 and 0.9 in parallel
```

```ask
99.9% uptime downtime
```

- MTBFEstimate
- SurvivalChance
- ReliabilityTestTime
- ReliabilityTestUnits
- WeibullSurvival
- WeibullLife
- SeriesReliability
- ParallelReliability
- SpareReliability
- SurvivalAtRate
- AvailabilityShare
- DowntimeOf

## Not there yet

- Fitting a Weibull distribution to times of failure.
- Optimal plans that a computer searches, plans for mixtures, and tests that go on until they are decided.
- The tables of printed standards such as ISO 2859, which are protected.
