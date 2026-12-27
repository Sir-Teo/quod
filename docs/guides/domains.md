# Modular arithmetic and finite fields

For students of algebra, number theory and cryptography. Here you calculate with other numbers than the ordinary ones: with remainders modulo a number, and in fields with 4, 9 or 256 elements.

## Say where

In a question write `mod 7`, `in Z_7`, `over GF(9)` or `over Q` at the end. In a call add one option: `Modulus -> 7`, or `Over -> FiniteField[9]`.

```ask
factor x^4+1 mod 5
```

```quod
Factor[x^4 + 1, Modulus -> 5]
```

- IntegersModulo
- FiniteField
- Domain
- InDomain

Elements of two different domains cannot be mixed.

## What there is

```ask
multiplication table of Z_6
```

```ask
is Z_6 a field
```

- DomainFacts
- FieldCheck
- AdditionTable
- MultiplicationTable
- InvertibleElements
- ZeroDivisors
- GeneratorElements
- SquareElements

## Equations

```ask
solve x^2 = 2 mod 7
```

```ask
solve 6x = 4 mod 10
```

The modulus need not be prime here. Every solution is put into the equation before you see it.

- Solve
- RootsIn
- LinearSolve

## Polynomials

```ask
is x^2+1 irreducible mod 3
```

Factoring needs a prime modulus. If yours is not prime, the answer says what it is made of.

- Factor
- IrreducibleOver
- PolynomialGCD
- PolynomialExtendedGCD
- IrreduciblePolynomials
- MinimalPolynomial

## Finite fields

```ask
inverse of x+1 in GF(9)
```

A field with 9 elements is made by a polynomial. The first one that works is taken, and the answer names it. To choose your own, write `GF(8) with x^3+x^2+1`.

- ValueIn
- InverseIn
- OrderIn
- LogIn

## Matrices

```ask
inverse of {{3,3},{2,5}} mod 26
```

This is the step that the cipher of Hill needs to read a message. A `*` between two matrices means rows times columns:

```ask
{{1,2},{3,4}} * {{2,0},{1,1}} mod 5
```

- Det
- Inverse
- MatrixRank
- RowReduce
- NullSpace
- MatrixPower
- SmithForm
- HermiteForm

## Not there yet

- p-adic numbers.
- Polynomials in several letters modulo others.
