# Calculus

For everybody who asks how fast something changes or how much comes together. Derivatives, integrals, limits and series, exact where that is possible, with the steps.

## How fast does it change?

```quod
D[x^2 Sin[x], x]
```

```ask
tangent to x^3 at x = 2
```

- D
- Derivative
- TangentLine
- ImplicitD
- FirstPrinciples
- Grad

## How much comes together?

Most integrals can be checked: the derivative of the answer has to give back the question. Then the mark says **proved**.

```quod
Integrate[1/(1 + x^2), x]
```

```quod
Integrate[Sin[x], {x, 0, Pi}]
```

- Integrate
- NIntegrate
- AreaUnder
- AreaBetween
- ArcLength
- VolumeOfRevolution

## Where does it lead?

```quod
Limit[Sin[x]/x, x -> 0]
```

- Limit
- Series
- TaylorPolynomial
- Residue

## Long sums

```quod
Sum[1/n^2, {n, 1, Infinity}]
```

- Sum
- Product
- NSum
- SumConvergence
- GeneratingFunction

## Equations with a derivative in them

```quod
DSolve[y'[x] == -2 y[x], y[x], x]
```

- DSolve
- NDSolve
- LaplaceTransform

In words, with pictures and for other kinds of them: [Differential equations](guide:change).

Start with [Calculus in pictures](tutorial:calculus) if all this is new to you.

## Not there yet

- Integrals along a line or over a surface.
- The steps of methods such as Newton's and Simpson's, one by one.
