# Numbers

For everybody who counts, rounds or needs more digits than a pocket calculator has. Fractions and roots stay exact until you ask for a decimal number.

## Exact and rounded

`1/3` stays one third. A number with a point in it is a rounded one, and so is everything that is made from it.

```quod
1/3 + 1/4
```

```quod
N[Pi, 50]
```

- N
- Rationalize
- Precision
- Accuracy

## Round it

Halves go to the even neighbour, so 2.5 becomes 2 and 3.5 becomes 4. If you were taught otherwise in school, `RoundedPlaces` is what you know.

```quod
Round[{2.4, 2.5, 3.5}]
```

- Round
- Floor
- Ceiling
- IntegerPart
- FractionalPart
- RoundedPlaces
- SignificantPlaces

## Whole numbers

```quod
FactorInteger[2026]
```

```quod
100!
```

- Divisors
- FactorInteger
- GCD
- LCM
- Mod
- Quotient
- PrimeQ
- NextPrime
- Prime
- PrimePi

## Digits and other bases

```ask
2026 in binary
```

- IntegerDigits
- FromDigits
- DigitCount
- DigitSum
- BinaryForm
- RomanNumeral
- IntegerName

## Complex numbers

`I` is the number whose square is -1.

```quod
(2 + 3 I)^2
```

- Re
- Im
- Abs
- Arg
- Conjugate
- ComplexExpand

## Numbers by chance

- RandomInteger
- RandomReal
- RandomChoice
- RandomSample

More about the ways to write a number is in [Ways to write a number](guide:numerals).

## Not there yet

- Starting the random numbers at a fixed place, so that they come out the same again.
- `BaseForm` leaves the number as it is. Use `BinaryForm` or `IntegerDigits`.
- `PossibleZeroQ` and the switches for working precision have a name and no answer yet.
