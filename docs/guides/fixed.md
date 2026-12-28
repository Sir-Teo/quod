# Fixed-point numbers

For anyone who programs a small processor, a signal processor or a chip.

## A number in a format

```ask
0.1 as Q15
```

The answer shows what is stored, bit by bit, and by how much it is off.

- ToFixed
- FixedValue
- FixedInteger
- FixedError
- FixedBits
- RoundingWays

And back again:

```ask
what is 0x0CCD in Q15
```

- FromFixed

## Which numbers fit?

```ask
range of a signed 12 bit number with 8 bits after the point
```

- FormatFacts
- FormatFor
- WordLengthFor
- FixedFormat

> **Two names for one word.** ARM counts the sign bit before the point and TI does not, so `Q8.8` and `Q7.8` are the same 16 bits. Quod takes the naming that gives a word of 8, 16, 32 or 64 bits, and says both.

## Sums and products

```ask
0.75 + 0.5 in Q15
```

This one does not fit. Some processors stop at the largest number (saturate), others begin again at the smallest (wrap around); both are shown.

- FixedArithmetic
- FixedWorking
- ProductFormat
- SumFormat
- RoundingNoise
- SineTable

## Can this filter overflow?

```ask
does y[n] = 0.5 x[n] + 0.9 y[n-1] overflow in Q15
```

The answer has two sides: a bound that is proved for every input up to 1, and the worst input that was found, so that you see how close they are.

- FilterOverflow
- FilterOverflowPlot
- RoundedFilter
- CoefficientTable
- LimitCycle
- RoundedController

Not there yet: finding the shortest words for a whole filter, and the errors of programs with floating point numbers.
