# Systems in time

For everybody who wants to see what happens next: how a weight on a spring swings, how a room warms up, when a tank is full, whether a controller holds its value.

## Ask for a well-known one

```ask
mass on a spring with friction
```

```ask
heater with a switch at 20 °C and 22 °C
```

The pictures have sliders. Where there is an exact answer you get it as well.

- SpringMassPlot
- SpringMassMotion
- ThermostatPlot
- ThermostatBetween
- ThermostatCycle
- TankPlot
- TankLevelAtRest
- TankDrainTime
- BouncingBallPlot
- BouncingBallTimes
- PendulumSwingPlot
- MotorStartPlot

## Put one together from parts

A line is one part: what it is, where it is, and its values. Parts that name the same place are joined there. `wall` is a place that does not move.

```ask
simulate mass m 2 kg at 10 cm; spring m wall 50 N/m; damper m wall 1 N s/m
```

There are parts for motion, turning, electricity, heat and water, and one controller for all of them.

- SystemParts
- SimulationPlot
- SimulationTable
- SystemAt
- SystemEvents
- WhenReaches
- SystemEquations
- SystemModel

## Or from equations

```quod
SimulationPlot["x' = v; v' = -9.81; x(0) = 2; v(0) = 0; when x < 0: v = -0.7 v and x = 0", 3]
```

`x'` is how fast x changes. A line with `when` happens at the moment at which its condition becomes true, a line with `every 0.1:` again and again. Numbers in equations have no units, so use the same ones everywhere.

```ask
simulate x' = x - x y; y' = x y - y; x(0) = 2; y(0) = 1
```

- EquationsPlot

## Or from blocks

```ask
block diagram of step -> e -> pid 2 1 0 -> 1/(s^2+s) -> y; y -> -e
```

Plain names are points where signals meet. With a minus sign a signal is taken away there. The same text can be simulated.

- BlockDiagram

## How far to trust it

Each system is followed twice with different accuracy, and only what both runs agree on is shown. If a letter has no value, or two parts want to settle the same thing, you are told which. If something switches ever faster, the run ends there and says when. A very short visit beyond a limit can be missed.

## Not there yet

- Friction that holds until the pull is strong enough.
- Bodies in space that attract each other.
- Dead times, and files of the language Modelica.
