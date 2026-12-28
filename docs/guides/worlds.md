# Small worlds

For everybody who wants to see how something works by playing with it. A pendulum, a planet, foxes and rabbits, a traffic jam: fourteen small worlds, each with its rules and with what it leaves out.

## Play

```ask
simulate a pendulum
```

Every setting has a slider. The first one is the time, and the button beside it lets the time run. Nothing moves before you press it. With the keyboard, go to a slider with the tab key and move it with the arrows.

```ask
throw a ball at 45 degrees on the moon
```

Give it some air with the last slider: a second line then shows the same throw without it.

## Things that move

- PendulumWorld
- ThrowWorld
- SpringWorld
- PlanetWorld
- GasWorld
- WaveWorld

## Things that change

```ask
predator and prey
```

- PredatorPreyWorld
- PopulationWorld
- EpidemicWorld
- HeatWorld
- CircuitWorld

The epidemic is a model to learn from and no forecast. In it everybody meets everybody, and nobody changes what they do.

```ask
herd immunity threshold for r0 = 4
```

- HerdImmunity
- EpidemicSize

## Chance at work

```ask
coins piling up
```

- CoinWorld
- QueueWorld
- TrafficWorld

These worlds draw random numbers. The setting `run` picks a row of them: the same number gives the same run again, and another number gives another one.

## Behind the picture

How does it work, and how does the real thing differ? Both questions have an answer for every world.

```ask
how does the pendulum simulation work
```

```ask
what does the pendulum simulation leave out
```

- WorldEquations
- WorldLimits
- WorldSettings
- WorldKept

## The numbers

A picture is only a picture. The numbers behind it come as a list, as a table or as a chart.

```quod
WorldValues["throw", {"gravity" -> "Moon"}, 100]
```

- WorldValues
- WorldTable
- WorldChart
- OpenWorld
- WorldAt
- Worlds

## How far to trust it

Every world is compared with exact solutions or with a second calculation by other software. What has to stay the same, such as the energy of a pendulum without friction, is watched: WorldKept says how well a run keeps it. The numbers still come from steps and are rounded, so they carry the grade of a machine calculation and not that of a proof.

## Not there yet

- Several planets that pull at each other. Two pendulums joined to each other are in the guide Laws of motion.
- Worlds with rules of your own. Manipulate makes a picture of any formula move until then.
- Two worlds that work on each other.

The Game of Life, Langton's ant and random walks are in [Rules at work](guide:automata).
