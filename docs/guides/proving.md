# Is it true? Proofs and counterexamples

For anybody who has a rule and wants to know if it always holds. Ask in words, or write the rule down. The answer is a proof, or numbers for which the rule fails, or an honest "I can't tell".

## Ask

```ask
is it true that (a+b)^2 = a^2 + 2 a b + b^2
```

```ask
is it true that (a+b)^2 = a^2 + b^2
```

One case where a rule fails is enough to sink it, so the answer begins with the numbers. Work them out yourself.

These beginnings all work: **is it true that**, **prove that**, **show that**, **for all**, **if ... then ...**. Letters stand for real numbers, unless you say something else, such as "for every whole number n". The line above the answer says how your sentence was read. Look there first.

```ask
if a+b+c = 0 then a^3+b^3+c^3 = 3 a b c
```

```ask
n^3 - n is divisible by 6 for every whole number n
```

```ask
1 + 2 + ... + n = n(n+1)/2
```

```ask
sqrt(2) is irrational
```

```ask
there are infinitely many primes
```

You can also say **if and only if**, **unless**, **at least one of**, **exactly one of**, **neither ... nor**, **there is**, **a divides b**, **it is not true that**, **is never negative**. A sentence that can be read in two ways is asked back.

```ask
n is even if and only if n^2 is even
```

```ask
there is a whole number n with n^2 = 50
```

Roots and absolute values work, too. In a proof √t stands for the number that is not below 0 and has the square t.

```ask
is it true that sqrt(x^2) = x
```

## A rule or an equation?

`x^2 = 5x` can be a question, *for which x?*, or a claim, *for every x*. Without more words Quod solves it. Say **is it true that** if you mean the claim.

```ask
is it true that x^2 = 5x
```

```ask
if x^2 = 5x then x = 0 or x = 5
```

Units are no letters: `1 h = 3600 s` is about an hour and a second.

```ask
is it true that 1 h = 3600 s
```

## True, but not everywhere

Nobody can divide by 0. Where a rule needs that something is not 0, the answer says so.

```ask
is it true that (x^2-1)/(x-1) = x + 1
```

## From a law of nature

No proof shows that a law of nature is right. What can be proved is that something follows from it. Such an answer is called **follows**, and it names everything that it rests on.

```ask
by Newton's second law: work to bring 2 kg from rest to 3 m/s is 9 J
```

```ask
by steady braking: twice the speed needs twice the way
```

```ask
why has 2 kg at 3 m/s an energy of 9 J
```

There are 26 laws so far, all of them from mechanics: Newton's second law, steady acceleration, work, weight, friction, circular motion, gravity, springs, levers and some more. When you ask for a number, as in "kinetic energy of 2 kg at 3 m/s", the answer names the laws under its formula as well, where we have written them down. **No person has compared our wording of them with a textbook yet**, and the answers say so.

## Don't believe us

The page offers a **proof file**. It holds every step, down to single rules such as "if two things are equal, one can stand in the place of the other". Two small programs in the folder `proof` of our source code read such files. They were written apart from each other, one in Rust and one in Python. The second file is for [Lean](https://lean-lang.org), a proof checker of other people, which needs nothing of ours to run it.

The part of Quod that finds proofs is large and may have faults. It doesn't matter much: if it writes nonsense, the checker refuses the file and you get no answer. But read the sentence that the checker says back. It tells what was proved, and only you know if that is what you meant.

## What it can't do

- **Not a no.** "I can't tell" means that neither a proof nor a counterexample was found. The statement may still be true.
- Statements can use numbers, letters, plus, minus, times, division, whole powers, equal, less and greater, whole and natural numbers, divisibility, square roots, absolute values, primes, and sums such as 1 + 2 + ... + n. **Sine, logarithm, integrals and limits are not there yet.** For triangles, circles and lines see the guide about constructions.
- It finds proofs of the kind that fit on a page at school. It does not find what mathematicians need years for.
- It can't read your own proof yet and tell you which line is wrong.
- Numbers from the world, such as a population, can't be proved. A source says them.

```ask refused
every even number above 2 is a sum of two primes
```
