# Sections, trusses and frames

For everybody who learns or checks statics: where the centre of a T lies, what each support of a long beam has to give, which bars of a truss are pulled and which are pushed.

**No page here is a design approval.** The forces, moments and movements of a system that you describe are calculated. Whether it is strong enough, how much it may carry and which section to buy stays with an engineer, who knows the code of the country, the joints, the buckling and the safety factors.

## Sections of any shape

```ask
section properties of a T 100 x 80 x 10 mm
```

The height comes first, then the width, then the thickness. A `T`, `L`, `U` or `Z`, a cross, a triangle, a trapezoid, an ellipse or a hexagon will do, and so will the corners of a shape of your own. If the thickness is missing you are asked for it, because no answer without it would be right.

- ShapeProperties
- ShapeSecondMoment
- SecondMomentAbout
- ShapeCentre
- PlasticModulus
- ShapeCorners
- ShapePlot

Plain rectangles, pipes, boxes and I-shapes are in the guide [Engineering](guide:engineering), and how a bar resists twisting is in [Fields: heat, stress, twist and waves](guide:meshes).

## Beams on many supports

```ask
continuous beam 2 spans of 5 m with 8 kN/m
```

Say how long the spans are, or how long the beam is and where its supports lie. A beam may stick out:

```ask
beam 6 m long supports at 0 and 4 m with 2 kN at the end
```

The support at the other end then has to hold the beam down, and the answer says so. A moment is given with the side on which it stretches the beam. With `E` and `I` you also get the deflection.

- SpanAnalysis
- SpanMoments
- SpanDeflection
- SpanAt
- SpanPlot

## Trusses

```ask
triangular truss 4 m wide 1.5 m high with 12 kN at the top
```

A truss of your own is written with its joints, its bars, its supports and its loads:

```ask
truss A(0,0) B(4,0) C(2,3) bars AB BC AC pin A roller B 10 kN down at C
```

The joints are in metres. If there are too few bars, no forces are given: you are told which joint can move, and where to.

- TrussForces
- BarForce
- SupportForces
- StableQ
- TrussPlot

## Frames

```ask
portal frame 6 m wide 4 m high with 10 kN/m on the beam and fixed feet
```

In a frame the corners are stiff. The pictures show the bending moment, the shear force, the force along the bars, and how the frame bends. Every system is worked out twice, once by the least energy and once by the stiffness of the bars. If the two do not agree, there is no answer.

- FrameAnalysis
- FramePlot

## Not there yet

- The sizes of rolled beams such as IPE 200 or W8x31: no table of them that may be passed on freely has been found. Type the sizes that the maker gives.
- The load at which a frame buckles, and how a frame vibrates. A single column is in [Engineering](guide:engineering).
- Frames in space.
