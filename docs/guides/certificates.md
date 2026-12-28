# Certificates: an answer that others can check

For anybody who needs more than "the computer says so": pupils who have to show how, teachers, people who write programs. A certificate is a sentence, its reasons, and a file. A small program that finds nothing by itself reads the file and says back what it proves.

## Primes and divisors

```ask
certificate that 2^31 - 1 is prime
```

That no number divides a large number takes too long to show one by one. The certificate goes another way, found by Vaughan Pratt: it names the prime factors of the number before it, and powers whose remainders only fit if the number is prime. Each of those factors is shown to be prime in the same file.

```ask
prime factorization of 5040 with proof
```

```ask
gcd of 48 and 180 with proof
```

The last one writes the divisor with both numbers. Whatever divides both divides this sum as well, so nothing larger can.

- PrimeCertificate
- FactorCertificate
- GcdCertificate

## Formulas

```ask
certificate that (a-b)^2 equals a^2 - 2ab + b^2
```

```ask
write x^2 - 6x + 10 as a sum of squares
```

A square is never below 0, so a sum of squares isn't either. If the formula is below 0 somewhere, you get that place instead.

```ask refused
write x^2 - 5 as a sum of squares
```

```ask
write x^2 y - y as a combination of {x - 1, y^2}
```

This shows that the first formula is 0 wherever both others are.

- IdentityCertificate
- SquaresCertificate
- IdealCertificate

## Derivatives, limits and sums

```ask
derivative of x^4 - 3x with proof
```

```ask
epsilon delta proof for the limit of 3x + 1 at 2
```

```ask
antiderivative of 3x^2 + 1 with proof
```

An antiderivative is checked by taking its derivative. The file goes back to the definition: for every distance e there is a distance s. If you have an answer already, ask whether it is right.

```ask refused
prove that the derivative of x^3 is 2x^2
```

```ask
sum of 1/(k(k+1)) with proof
```

A sum is shown for the first number, and then from each number to the next.

- DerivativeCertificate
- AntiderivativeCertificate
- LimitCertificate
- SumCertificate

## Solutions of equations

```ask
solve x + y = 3 and x - y = 1 with proof
```

Putting the numbers in shows that they fit. The file shows the other half, too: nothing else fits.

- SolutionCertificate
- SolutionClaimCertificate

## Statements that are always true

```ask
proof that p -> q is equivalent to not q -> not p
```

A truth table with its reasons: every letter is true or false, and the file goes through all cases. It takes up to 6 letters.

- TautologyCertificate

## Money, chance and means

```ask
proof for 1000 at 5% for 10 years
```

The file has the rule for one year as its condition, and then every single year, in exact fractions. If somebody tells you what a balance grows to, ask whether it is right.

```ask refused
prove that 2000 at 3% for 4 years is 2300
```

```ask
prove the probability of at least one six in 4 rolls
```

```ask
prove the birthday problem
```

What a file can't show is that dice are fair or that birthdays are spread evenly. Such things are supposed, and the first line of the reasons says them.

```ask
mean of 2, 4 and 9 with proof
```

- BalanceCertificate
- AtLeastOnceCertificate
- BirthdayCertificate
- MeanCertificate

## Sets

```ask
A ∩ (B ∪ C) = (A ∩ B) ∪ (A ∩ C)
```

```ask
if A ∩ B = A ∩ C then B = C
```

You can write **union**, **intersect**, **minus**, **is a subset of** and **complement of** instead of the signs, and A' for the complement. A ∪ B ∩ C without brackets isn't read, because books differ in what comes first.

## The angles of a triangle

```ask
the angles of a triangle add up to 180 degrees
```

Here the file does only a part, and the page says which: it holds equations between coordinates. The step from them to the angles is written in words, and you have to follow it yourself. That is why the answer isn't called proved.

## The file

Below an answer stand two files. The first is for our checkers, two short programs in the folder `proof` of our source code. The second is for [Lean](https://lean-lang.org), a proof checker of other people. In a notebook you get them with a call:

- ProofFile
- LeanFile
- CheckProofFile

A file that was changed by one sign is refused, or it proves another sentence. So read what the checker says, and not only that it says yes.

## What it can't do

- Certificates for formulas know letters, fractions, whole powers and + - * /. **No sine, logarithm or exponential function**, so the antiderivative of 1/x has no certificate. Statements about e^x and ln x in your own words do get proofs.
- Files about interest, chances and birthdays have 1 to 120 steps.
- "No certificate was found" doesn't mean that the statement is wrong. Only a counterexample shows that.
- More about statements in your own words is in the guide about proofs.
