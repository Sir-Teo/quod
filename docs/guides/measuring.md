# Measured values and their errors

For everybody who measures something and wants to say how good the result is: pupils in the laboratory, craftsmen, engineers.

A ± is typed as `±`, `+-` or `+/-`. It is taken as one **standard uncertainty**: about two of three values lie within it. A limit that is never passed is something else, and there is a question for it below.

## Calculating with errors

```ask
2.30 +- 0.05 times 4.1 +- 0.1
```

The working shows how much each value adds. A whole formula does as well, with units:

```ask
V = pi r^2 h with r = 2.0 ± 0.1 cm and h = 5.0 ± 0.2 cm
```

- UncertaintyBudget
- UncertaintyShares
- AroundReplace
- CombineUncertainties

Two equal values count as two measurements. If the same one stands twice in a formula, use a letter: `x*x with x = 3.0 ± 0.1` is not `3.0 ± 0.1 times 3.0 ± 0.1`.

Errors are carried by the slope of the formula. Near a minimum the slope is 0, and that would mean no error at all. The answer then says so and gives a range from a simulation:

```ask
x^2 with x = 0 ± 0.1
```

## The same thing measured several times

```ask
mean of 9.8, 10.1, 9.9 with its error
```

- RepeatedMeasurement
- MeanAround
- MeasurementsNeeded
- CombineMeasurements

## Do two values agree?

```ask
does 5.2 +- 0.1 agree with 5.0 +- 0.05
```

- MeasurementsAgree
- MeasurementError
- RoundMeasurement

`percent error of 9.8 against 9.81` compares with a value that is known to be true.

## Limits, scales and data sheets

```ask
2% of full scale 100 V at a reading of 40 V
```

- InstrumentAccuracy
- ResolutionUncertainty
- LimitUncertainty
- ToleranceStack
- ExpandedUncertainty
- CoverageFactor
- EffectiveDegreesOfFreedom

```ask
tolerance of three parts 10 +- 0.1
```

## The words

`difference between accuracy and precision`, `what is a systematic error`: short answers in plain English.

- MeasuringTerm

## Not there yet

- Other shapes than the bell curve carried through a formula (JCGM 101).
- Several results at once with the errors that they have in common.
- Tests between laboratories.

A calibration line is a fit: see [Curves through data](guide:fits).
