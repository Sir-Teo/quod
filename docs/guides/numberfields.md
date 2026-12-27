# Equations in whole numbers and number fields

For whoever looks for whole numbers and nothing else: puzzles about squares and coins, number theory at school and at university, a first look at the curves of cryptography.

## Equations in whole numbers

```ask
3x + 5y = 1 in integers
```

```ask
positive integer solutions of xy = 12
```

Say `in integers`, `in positive integers` or `in natural numbers`. Without that an equation is solved in all numbers.

- IntegerSolutions
- PositiveSolutions
- NaturalSolutions

## Pell's equation

```ask
x^2 - 61 y^2 = 1
```

The smallest solution can be long although the equation is short. The answer says how all others come from it.

- PellSolve
- PellEquation
- PellPicture

## Sums of squares and coins

```ask
write 65 as a sum of two squares
```

```ask
largest number that cannot be made with 6, 9 and 20
```

```ask
is 5 a congruent number
```

- SumOfPowers
- SumOfThreeSquares
- SumOfFourSquares
- SumOfTwoCubes
- PowersRepresentations
- UnreachableAmounts
- FrobeniusNumber
- CongruentNumberQ

A congruent number is the area of a right triangle whose sides are fractions. That a number is not one is proved. That it is one is shown by a triangle where one was found; otherwise the answer rests on the conjecture of Birch and Swinnerton-Dyer, and says so.

## Which formula gives this number

```ask
which formula gives 2.4048
```

```ask
polynomial with root 1.41421356
```

Many formulas come close to a few digits. So these answers are guesses, and each is shown with the digits that it was tested with. More digits make a better guess.

- FormulaGuess
- GuessPolynomial
- RootApproximant
- FindIntegerNullVector

## Gaussian integers

```ask
factor 5 in the gaussian integers
```

- GaussianFactors
- GaussianPrimeQ
- GaussianGCD

## Quadratic fields

```ask
class number of Q(sqrt(-23))
```

```ask
does 7 split in Q(sqrt(2))
```

```ask
is Z[sqrt(-5)] a unique factorization domain
```

- QuadraticFieldFacts
- NumberFieldClassNumber
- ClassGroup
- ReducedForms
- NumberFieldFundamentalUnits
- PrimeSplitting
- UniqueFactorizationQ
- HeegnerNumbers

Calculating with the elements of such fields is in [Domains](guide:domains).

## Lattices

```ask
shortest vector in the lattice {{201, 37}, {1648, 297}}
```

- LatticeReduce
- ShortestVector
- LatticePicture

## Elliptic curves

```ask
add (1, 1) and (0, 1) on y^2 = x^3 - x + 1
```

```ask
points on y^2 = x^3 - x + 1 modulo 101
```

```ask
rank of y^2 = x^3 - 25x
```

The rank is given as two bounds. Where they agree it is known. Where they do not, the answer leaves it open.

- EllipticCurveFacts
- EllipticAdd
- EllipticMultiple
- EllipticTorsion
- EllipticRankBounds
- EllipticPointCount
- EllipticGroup
- EllipticAddModulo
- EllipticMultipleModulo

## Not there yet

- Fields of higher degree than 2.
- Conductors, L-functions and heights of points.
- Maps between elliptic curves.
