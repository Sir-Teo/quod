# Laws of motion

From the energies of a thing to its equations of motion, after Lagrange and Hamilton. Name a system or type its energies.

## The equations

```ask
equations of a double pendulum
```

```ask
lagrangian of a bead on a turning hoop
```

- EquationsOfMotion
- LagrangianOf
- MotionEnergies
- MotionAccelerations
- NewtonEquations
- MechanicalFreedom

With every answer stands how each coordinate is counted: which way is positive, and from where an angle begins. The picture shows it.

```ask
draw a double pendulum
```

- MotionPicture
- MovingSystems
- MotionLetters

There are over thirty systems: pendulums of all sorts, masses on springs, weights over pulleys, beads on hoops and rods, slopes and wedges, a planet, a top, a charge in a magnetic field. Each of them is written down only as the places of its masses. EquationsOfMotion makes the equations from that after Lagrange. NewtonEquations makes them a second time from the forces and only answers if both ways agree.

## Your own energies

```ask
L = m x'^2/2 - k x^2/2
```

```ask
T = 1/2 m (x'^2 + y'^2), V = k (x^2 + y^2)/2 + c x y
```

A letter with a prime is something that moves. Every other letter is taken as fixed. Friction is given as `D = b x'^2/2`.

## Hamilton's way

```ask
hamiltonian of a mass on a spring
```

- HamiltonianOf
- HamiltonEquations
- MotionMomenta
- PoissonBracket

## What is kept, and where it rests

```ask
conserved quantities of a planet
```

```ask
equilibrium points of a pendulum
```

- KeptQuantities
- RestPoints

On a hoop that a motor turns, the energy is not kept, but another function is, and the answer says so. Friction takes energy, and then nothing is promised.

## Small motions and modes

```ask
modes of two coupled masses
```

```ask
modes of masses 1, 1 with springs 100, 50, 100
```

- SmallMotions
- NormalModes
- ModePicture
- LinearizedMotion

LinearizedMotion gives the matrices with which StateFeedbackGains and the other functions of the guide Control go on, for example to keep a pendulum standing on its cart.

## The force in a rod

```ask
tension in the rod of a pendulum
```

- HoldingForce

## See it move

```ask
simulate a double pendulum
```

- MotionRun
- DoublePendulumWorld
- MotionMoment
- MotionState
- EnergyDrift

The triangle beside the time lets it run. Every run is made twice with different steps and shown only as long as both agree. For a double pendulum that is not for ever: the smallest difference grows and grows.

## With numbers

```ask
atwood machine 3 kg and 2 kg
```

```ask
conical pendulum 1 m at 30 degrees
```

- AtwoodMachine
- TablePull
- ConicalPendulum
- HoopRest
- BallLeaves
- BallLeavesAnywhere
- SpinStability

## Words

```ask
what is a lagrangian
```

- MechanicsTerm
- GeneralizedCoordinates

## Not there yet

- Robots with many joints, and wheels that are steered.
- Fields, such as a string with an energy at every place.
- Sticking friction and things that hit each other.
