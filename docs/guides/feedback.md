# Control

For students and tinkerers with a loop: a motor that should hold its speed, a heater that should hold its temperature.

A system is written by its transfer function in s, such as `1/(s^2+s+1)`. Write the brackets: `1/s(s+1)` can mean two things and is not read.

## Is it stable?

```ask
is 1/(s^2+s+1) stable
```

The answer is counted in fractions, after Routh, and not read off rounded poles. A pole and a zero that cancel each other on paper are named, because in the real thing they are still there.

- StableSystem
- StableLoop
- StableMatrix
- SystemPoles
- SystemZeros
- PoleZeroPlot
- PoleDamping
- RouthTable

With a letter for the gain you get the exact range:

```ask
for which K is K/(s(s+1)(s+5)) stable in closed loop
```

- StableGains
- CriticalGain

## After a step

```ask
step response of 1/(s^2+s+1)
```

- StepResponse
- StepPlot
- StepFormula
- ImpulseFormula
- ImpulsePlot
- DCGain
- OvershootOf
- DampingFor

## By frequency

```ask
phase margin of 10/(s(s+1))
```

If the gain is 1 or the phase a half turn at several frequencies, all of them are listed and the smallest margin counts.

- LoopMargins
- BodePlot
- NyquistPlot
- SwingResponse
- SystemBandwidth

## Closing the loop

```ask
root locus of 1/(s(s+2)(s+4))
```

Pull the slider and see where the poles of the closed loop go.

- FeedbackConnection
- RootLocusPlot
- LoopStepPlot
- SteadyStateError
- SeriesConnection
- ParallelConnection

## A controller

```ask
pid for 10% overshoot for 1/(s^2+3s+2)
```

- PIDForOvershoot
- ZieglerNichols
- ZieglerNicholsRule
- PIDController

Try every controller with small steps, with limits on what it may do, and with a way to switch it off.

## States and steps

```quod
StateFeedbackGains[StateSpaceModel[{{0, 1}, {0, 0}}, {{0}, {1}}, {{1, 0}}], {-2, -3}]
```

- TransferFunctionModel
- TransferFunctionFormula
- StateSpaceModel
- StateSpaceOf
- StateFeedbackGains
- EstimatorGains
- ControllableSystem
- ObservableSystem
- SampledModel

A model in steps that is stable does not prove that the plant is so between the steps.

What becomes of a controller when a small processor rounds its numbers is in [Fixed-point numbers](guide:fixed).

## Not there yet

- Dead time, and systems with several inputs or outputs.
- Optimal control and the filter of Kalman.
- What comes out for any input other than a step or a knock.
