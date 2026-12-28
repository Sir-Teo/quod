# Vectors

For everybody who meets arrows: forces, movements, directions in space. Write a vector as (3, 4), as <1, 2, 3> or as 3i + 4j.

## Length and direction

```ask
magnitude and direction of (3, 4)
```

```ask
unit vector of (1, 2, 2)
```

- VectorLength
- VectorDirection
- VectorAlong
- VectorFromLength

## Two vectors

```ask
angle between (1, 0) and (1, 1)
```

```ask
cross product of (1, 2, 3) and (4, 5, 6)
```

The answer shows the working. A picture stands beside sums and angles in the plane, and its arrows can be dragged.

- DotProduct
- CrossProduct
- AngleBetweenVectors
- Projection
- VectorSum
- SumPicture
- ShadowPicture

## What vectors span

```ask
are (1, 2) and (2, 4) linearly independent
```

- LinearlyIndependentQ
- LinearCombination
- SpanBasis
- GramSchmidt
- SpannedArea
- TripleProduct

## Matrices that turn and mirror

```ask
rotation matrix by 90 degrees about the z-axis
```

A plain number in a call is in radians, as in `RotationMatrix[Pi/2]`. In a question say degrees. All turns go counterclockwise.

- RotationMatrix
- LineReflectionMatrix
- ScalingMatrix
- ShearingMatrix
- RollPitchYawMatrix
- MatrixPicture

Roll, pitch and yaw come in many orders. This one is roll about x first, then pitch about y, then yaw about z, about axes that stand still. The answer says so each time.

## About one matrix

```ask
properties of {{2, 1}, {1, 2}}
```

- MatrixProperties
- InvertibleMatrixQ
- OrthogonalMatrixQ
- RotationMatrixQ
- SingularValues

Solving, inverses and eigenvalues are in [Matrices](guide:matrices).

## Other coordinates

```ask
(1, 1, 1) in spherical coordinates
```

Distance first, then the angle from the z-axis, then the angle around it. Many books swap the two angles, so compare one point before you copy.

- ToPolarCoordinates
- ToSphericalCoordinates
- ToCylindricalCoordinates
- FromPolarCoordinates
- FromSphericalCoordinates

## Fields

```ask
is (2 x y, x^2) conservative
```

```ask
work done by (y, x) along (t, t^2) for t = 0 to 1
```

- Grad
- Div
- Curl
- GradientAt
- DirectionalDerivative
- PotentialFunction
- WorkAlong
- SphereFlux
- CurveLength

A field with a hole, such as (-y, x)/(x^2 + y^2), can have the curl 0 and still not be conservative. Then the answer says why it does not decide.

## Clouds of points

```ask
principal components of (1, 2), (2, 3), (3, 5), (4, 4)
```

- MainDirections
- MainDirectionsPicture

## Not there yet

- The Jordan form of a matrix.
- The vector potential of a field.
- Flux through any closed surface: for now a sphere around the origin, or a surface given in two letters.
