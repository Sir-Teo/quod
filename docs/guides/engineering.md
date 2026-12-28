# Engineering

For people who build, repair and learn: how a beam bends, what a bolt or a rod has to bear, which drill a thread needs, what a piece of steel weighs.

**No page here is a design approval.** These are sums from textbooks and figures from standards. Where people could be hurt, an engineer has to do the work, with safety factors, the codes of the country and a look at the real thing.

## Beams

```ask
simply supported beam 3 m 1 kn load in the middle
```

Say how long the beam is, what it carries and where. It lies on two supports unless you say `cantilever` or `fixed at both ends`. Beams that stick out or lie on more than two supports are in [Sections, trusses and frames](guide:frames). With the material and the section you also get millimetres and the stress:

```ask
deflection of a 3 m steel beam 50 x 100 mm with 500 N in the middle
```

The first size is the width, the second one the height. A board that stands is much stiffer than one that lies. A shelf works as well:

```ask
how much does a 90 cm oak shelf 20 mm thick 250 mm deep bend with 20 kg in the middle
```

- BeamAnalysis
- BeamDeflection
- BeamMoment
- BeamReactions
- CantileverAnalysis
- ProppedAnalysis
- BeamPlot

## Columns

```ask
buckling load of a steel column 3 m long 50 mm diameter
```

A long thin column gives way to the side long before it is crushed. If yours is too short for the formula, the answer says so and gives no figure.

- ColumnBuckling
- EulerLoad

## Sections

```ask
second moment of area of a box 40 x 40 x 3 mm
```

- SectionProperties
- SecondMoment
- BendingModulus
- SectionPlot

A sawn board is smaller than its name:

```ask
actual size of a 2x4
```

- LumberSize

## Stress and stretch

```ask
stress in a 10 mm bolt with 5 kn
```

- TensileStress
- RodStress
- HangingStress
- RodStretch
- Strain
- HookeStress
- ShearStress
- BendingStress
- ShaftStress
- ShaftTwist
- HoopStress
- VonMisesStress
- SpringRate
- SafetyFactor

## Materials

```ask
tensile strength of aluminium 6061
```

The figures are ranges from handbooks of the United States, each with its place. They are the lowest values that a standard promises for sheet, plate or bar, and not those of the piece in your hand.

- MaterialCard
- YieldStrength
- TensileStrength
- YoungsModulus
- ShearModulus
- PoissonRatio
- MaterialDensity
- WoodBendingStrength
- StrongerMaterial

```ask
weight of a steel rod 10 mm diameter 2 m long
```

- WeightOfPiece

## Screws

```ask
m6 tap drill
```

- ThreadCard
- ThreadPitch
- ThreadsPerInch
- TapDrill
- StressedArea
- BoltGrade
- BoltPull
- PreloadTorque
- TighteningTorque

## Wheels that turn each other

```ask
gear 50/17
```

- GearRatio
- GearTrain
- GearModule
- PulleySpeed
- BikeGear
- CuttingSpeed
- BearingLife

## Power from wind, water and the sun

```ask
hydropower of 2 m^3/s falling 50 m
```

- WindTurbinePower
- BetzLimit
- HydroPower
- SolarYield
- CapacityFactor

## Not there yet

- What a rope, a hook or a hoist may lift. That stays with the plate on the tool and with people who know the rules.
- The torque for a certain bolt, wrench sizes, clearance holes and fits such as H7/g6: their tables are not free.
- Strength of brass, cast iron, concrete, glass and plastics, and the sizes of rolled shapes such as IPE 200.
- Where the electricity of a country comes from.
