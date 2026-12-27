# Turns, tensors and curvature

For people who build games and robots, for whoever bends roads and lenses, and for students of relativity.

## Quaternions

```ask
quaternion for 90 degrees about z
```

```ask
rotate (1, 0, 0) by 90 degrees about the z-axis
```

A quaternion is written `w + x i + y j + z k`, or as four numbers with the plain number `w` first. Unity, Godot, three.js, glTF and ROS put `w` last, and the answer shows both. Turns follow the right hand.

- QuaternionFromRotation
- QuaternionProduct
- QuaternionInverse
- TurnOfQuaternion
- MatrixOfQuaternion
- QuaternionOfMatrix
- RotateByQuaternion
- RotateAboutAxis
- QuaternionBetween
- QuaternionSlerp
- TurnPicture

Rotation matrices for an angle and an axis are in [Vectors](guide:vectors).

## Three angles

```ask
quaternion for roll 0, pitch 30 degrees and yaw 90 degrees
```

Three angles say nothing without their order. Here the turns are about x, then y, then z, about axes that stand still. Another order is a word in the call: `QuaternionFromEuler[Pi/2, Pi/2, 0, "ZYX"]` turns about z first.

- QuaternionFromEuler
- EulerOfQuaternion

## How curves bend

```ask
radius of curvature of x^2 at 1
```

```ask
draw the osculating circle of x^2 at 1
```

- CurveCurvature
- CurvatureRadius
- OsculatingCircle
- OsculatingPicture
- CurveTorsion
- FrenetFrame
- ThreePointCurvature

## How surfaces bend

```ask
curvature of a torus
```

```ask
gaussian curvature of z = x y at (0, 0)
```

- SurfaceCurvatures
- GaussianCurvature
- MeanCurvature
- PrincipalCurvatures
- FirstFundamentalForm
- SecondFundamentalForm

The sign of the mean curvature hangs on which side the normal points to. The answer names the side.

## Curvature from a metric

```ask
christoffel symbols of the sphere
```

```ask
ricci scalar of the schwarzschild metric
```

```ask
is ds^2 = dr^2 + r^2 dtheta^2 flat
```

Metrics are known by name (sphere, polar coordinates, Schwarzschild, de Sitter, FLRW, hyperbolic plane and others), as `ds^2 = ...`, or as `Metric[{{1, 0}, {0, r^2}}, {r, theta}]`. Books differ in signs and in the order of indices. Here they are those of Misner, Thorne and Wheeler: the upper index stands first, time has the minus sign, and a sphere has positive curvature.

- MetricFacts
- ChristoffelTable
- RiemannTable
- RicciTable
- RicciScalar
- EinsteinTable
- KretschmannScalar
- FlatMetricQ

## Straightest lines

```ask
geodesic equations of the sphere
```

- GeodesicEquations
- GeodesicEnd
- GeodesicPicture

## Tables with several indices

```ask
tensor product of (1, 2) and (3, 4)
```

- TensorProduct
- TensorContract
- LeviCivitaTensor
- LeviCivitaSymbol
- TensorSymmetrize
- TensorAntisymmetrize

## Not there yet

- Indices as letters, differential forms and covariant derivatives.
- The Weyl tensor.
- Dual quaternions.
