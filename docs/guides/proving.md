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

You can also say **if and only if**, **unless**, **at least one of**, **exactly one of**, **neither ... nor**, **there is**, **a divides b**, **it is not true that**, **is never negative**, **infinitely many even primes**. A sentence that can be read in two ways is asked back.

```ask
n is even if and only if n^2 is even
```

```ask
there is a whole number n with n^2 = 50
```

```ask
the medians of a triangle meet in one point
```

Roots and absolute values work, too. In a proof √t stands for the number that is not below 0 and has the square t.

```ask
is it true that sqrt(x^2) = x
```

## For every, there is

The order of these words matters. Every number has a larger one, but no number is larger than all others.

```ask
for every real x there is y with y > x
```

```ask
there is y such that for all real x: y > x
```

Where something is there, the proof says how to find it, and shows that it fits. This also works for limits, with the words of the definition or without.

```ask
for every epsilon > 0 there is N such that for all n > N: 1/n < epsilon
```

```ask
the limit of (n+1)/n as n goes to infinity is 1
```

```ask
(-1)^n has no limit
```

```ask
the limit of 2^n/n! is 0
```

Say which kind of number you mean. Without that, some sentences are true for one kind and false for another, and Quod asks back.

```ask refused
every number has a square root
```

```ask
every positive number has a square root
```

## Functions, powers and logarithms

```ask
x^3 is increasing
```

```ask
the product of two odd functions is even
```

```ask
e^x >= 1 + x for all x
```

```ask
ln(a b) = ln a + ln b for a > 0 and b > 0
```

About e^x a proof uses two things only: e^(x + y) = e^x · e^y, and e^x ≥ 1 + x. Exactly one function is like that. Everything else is a lemma with its own proof in the file.

Irrational numbers and logarithms to any base work as well.

```ask
sqrt(2) + sqrt(3) is irrational
```

```ask
log_2(3) is irrational
```

## Complex numbers, groups and boxes

A complex letter stands for a + b i with two real numbers. The page writes the sentence with these, and then proves it.

```ask
|z + w| <= |z| + |w| for complex numbers z and w
```

In a group only its rules may be used: brackets can be moved, there is a neutral element e, and every element has an inverse. For a false sentence you get a small group in which it fails.

```ask
in a group, if a b = a c then b = c
```

```ask
in a group, a b = b a
```

If there are more things than boxes, two of them share a box.

```ask
among 13 people two are born in the same month
```

## Step by step

```ask
n! > 2^n for all n >= 4
```

```ask
if a_1 = 1 and a_(n+1) = 2 a_n + 1 then a_n = 2^n - 1
```

A rule may look back at two terms. Then the proof supposes the claim for two neighbours.

```ask
if F(1) = 1, F(2) = 1 and F(n+2) = F(n+1) + F(n) then F(n) < 2^n for every n >= 1
```

A long sum that stays below a number is harder than it looks, because the claim alone does not carry over from one number to the next. The proof shows a little more: how much room is left.

```ask
1 + 1/2 + 1/4 + ... + 1/2^n < 2
```

## Sine and cosine

A proof does not know what an angle is. It takes seven facts about sine and cosine as given, among them the addition formulas and sin²x + cos²x = 1, and shows what follows from them. So the answer is called **follows**, and the file names what it rests on.

```ask
prove that sin(2x) = 2 sin(x) cos(x)
```

```ask
is it true that sin(x + y) = sin(x) + sin(y)
```

The second one is refused with rounded values of sine. That is a check, not a proof, and the answer says so.

Bounds work even where they are met exactly, and so does the search for the one angle that breaks a rule.

```ask
3 sin(x) + 4 cos(x) <= 5
```

```ask
sin(x) < 1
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
twice the speed means twice the energy
```

```ask
why has 2 kg at 3 m/s an energy of 9 J
```

```ask
the period of a pendulum doubles if its length is four times as large
```

There are 29 laws so far, most of them from mechanics, and two about electric currents: Newton's second law, steady acceleration, work, weight, friction, circular motion, gravity, springs, levers and some more. When you ask for a number, as in "kinetic energy of 2 kg at 3 m/s", the answer names the laws under its formula as well, where we have written them down. **No person has compared our wording of them with a textbook yet**, and the answers say so.

## Write the proof yourself

In the notebook, choose **Proof** between two cells or press Alt+6. The first line is the statement, and every line below it is one step, written as in an exercise book. On the first page the same works with Shift+Enter for a new line.

```ask
Prove: if n is odd then n^2 is odd
n = 2k + 1
then n^2 = 4k^2 + 4k + 1
= 2(2k^2 + 2k) + 1
so n^2 is odd
```

After each line the page says one of these:

- **Follows**, and from which lines or conditions.
- **Does not follow**, with numbers for which everything above is right and this line is not.
- **Can't tell**: neither a proof nor such numbers were found. The line may be right. A smaller step often helps.
- **Not read**: the line was not understood, and nothing is said about it.

Under a line stands how it was read, if that looks different from what you wrote. A line that did not hold is not used further down. The end says what is still open, or that the proof is complete, with its file.

```ask
Prove: n^2 + n is even for every whole number n
Case 1: n is even
n = 2k
n^2 + n = 4k^2 + 2k + 1
```

**Hint** shows one step of a proof that the machine has found, only when you ask for it. A proof can have parts: **Case 1: n is even**, **By induction on n** with **Start: n = 1** and **Step: from n to n + 1**, **From left to right** for *if and only if*, or **Suppose** the opposite and write **contradiction** at the end. An empty proof offers these forms to fill in.

A line may be a large step. Then the page says so, and shows how it can be seen. Nothing that you write leaves your browser. Five exercises are in the tutorial [Prove it yourself](tutorial:own-proofs).

## Don't believe us

The page offers a **proof file**. It holds every step, down to single rules such as "if two things are equal, one can stand in the place of the other". Two small programs in the folder `proof` of our source code read such files. They were written apart from each other, one in Rust and one in Python. The second file is for [Lean](https://lean-lang.org), a proof checker of other people, which needs nothing of ours to run it.

The part of Quod that finds proofs is large and may have faults. It doesn't matter much: if it writes nonsense, the checker refuses the file and you get no answer. But read the sentence that the checker says back. It tells what was proved, and only you know if that is what you meant.

## What it can't do

- **Not a no.** "I can't tell" means that neither a proof nor a counterexample was found. The statement may still be true.
- Statements can use numbers, letters, plus, minus, times, division, whole powers, equal, less and greater, whole and natural numbers, divisibility, square roots, absolute values, primes, and sums such as 1 + 2 + ... + n. Factorials, e^x, ln x, functions and limits are there too. About sine and cosine it knows the addition formulas and what follows from them, but not their values at 30° or that sin x is at most x. Powers with a letter in the exponent are read for natural exponents. Derivatives, long sums and sets have files too, see the guide about certificates. Well-known statements about triangles, circles and lines have proofs with coordinates; for others see the guide about constructions.
- It finds proofs of the kind that fit on a page at school. It does not find what mathematicians need years for.
- Numbers from the world, such as a population, can't be proved. A source says them.

```ask refused
every even number above 2 is a sum of two primes
```
