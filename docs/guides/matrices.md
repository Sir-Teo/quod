# Matrices

For everybody with a table of numbers that does something: turns a picture, solves many equations, or mixes things. A matrix is a list of rows.

## Write and calculate

The point multiplies matrices. A star would multiply place by place.

```quod
{{1, 2}, {3, 4}} . {{0, 1}, {1, 0}}
```

- Dot
- MatrixPower
- Transpose
- IdentityMatrix
- DiagonalMatrix
- MatrixForm

## Solve and undo

```quod
Inverse[{{2, 1}, {1, 1}}]
```

```quod
LinearSolve[{{2, 1}, {1, 3}}, {3, 5}]
```

- Inverse
- LinearSolve
- LeastSquares
- RowReduce
- NullSpace
- MatrixRank
- Det
- Tr

## Directions that stay

```quod
Eigenvalues[{{2, 1}, {1, 2}}]
```

- Eigenvalues
- Eigenvectors
- Eigensystem
- CharacteristicPolynomial

## Take apart

- LUDecomposition
- QRDecomposition
- CholeskyDecomposition
- SingularValueDecomposition
- PseudoInverse

## Arrows

```quod
Cross[{1, 0, 0}, {0, 1, 0}]
```

- Norm
- Normalize
- Cross
- VectorBetween

Angles, projections, rotations and fields have a guide of their own: [Vectors](guide:vectors).

## See it

```quod
MatrixPlot[Table[Mod[i j, 7], {i, 0, 12}, {j, 0, 12}]]
```

What a matrix does to a house is in [Matrices move the plane](tutorial:matrices).

## Not there yet

- Very large matrices with mostly zeros.
- A proof for eigenvectors: they are marked **unverified**, so multiply once to see it.
