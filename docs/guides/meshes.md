# Fields: heat, stress, twist and waves

Many things have a value at every place: the temperature in a plate, the stress round a hole. People want to know it at one place, so that comes first, with an estimate of its error. The coloured picture comes second. It has lines with numbers, so nobody has to tell the colours apart.

## How warm a plate is

```ask
temperature in the middle of a square plate with left side at 100 C and the others at 0 C
```

Say how warm each side is kept, or that it is insulated. For another place count from the lower left corner:

```ask
temperature at (5, 5) cm of a plate 20 x 10 cm, left side 100 C, other sides 20 C
```

A plate of any other shape is given by its corners. It is worked out on three meshes, each twice as fine as the last, and what the three say together gives the value and the error.

- PlateTemperature
- PlateTemperaturePlot
- PlateMeshCheck

## How long until the middle is warm

```ask
how long until the middle of a 10 cm copper ball at 20 C reaches 90 C in water at 100 C
```

This is for a surface that has the outer temperature at once, as nearly in moving water. In air it takes much longer. It does not say whether food is safe to eat.

- TimeToMiddle
- MiddleTemperature

## In the ground

```ask
ground temperature 2 m deep with 0 C in winter and 20 C in summer
```

The answer has two figures, for ground that lets heat through slowly and for ground that does so quickly.

- GroundTemperature
- GroundSwing

## Holes and sheets

```ask
stress concentration factor for a 10 mm hole in a 50 mm wide plate
```

```ask
stress in the middle of a sheet 100 x 50 mm, left side fixed, right side pulled with 10 MPa
```

At some corners the stress has no limit: every finer mesh gives more. Such a corner is named, and there is no value for it.

- HoleStressFactor
- HoleStress
- HolePlot
- SheetStress
- SheetMovement
- SheetPlot

**No answer here says that a part is strong enough.** That stays with an engineer.

## Bars that are twisted

```ask
torsion constant of a rectangle 50 x 100 mm
```

For a round bar the torsion constant is the polar moment of area. For every other shape it is less, often far less.

- TorsionConstant
- TorsionStress
- TwistAngle
- TorsionPlot

## Strings, drums and skins

```ask
overtones of a string plucked in the middle
```

```ask
overtones of a drum
```

- PluckedOvertones
- PluckedStringPlot
- DrumTones
- DrumTone
- RectangularDrumTones
- DrumPlot
- SkinBulge

## The equations themselves

```ask
solve u_t = u_xx, u(0,t) = u(pi,t) = 0, u(x,0) = 3 sin(2x)
```

The heat equation and the wave equation on a line, held at 0 at both ends. The beginning is a polynomial or a sum of sines, and the answer is a formula.

- SineSolve
- SinePlot

## Not there yet

- Solids in space, contact and flow.
- Sides that give off heat to the air, and thick bodies that cool in air.
- Sheets and plates with holes of any place and shape; only the round hole in the middle of a strip is there.
- Partial differential equations of other forms.
