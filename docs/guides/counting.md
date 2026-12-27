# In how many ways?

For everybody who wants to count without writing everything down: seats, teams, codes, outfits, change, paths. Ask in your own words. Every answer shows how it was counted, and says what was meant by the question.

## People in a row

```ask
how many ways can 5 people sit in a row if 2 of them must sit together
```

```ask
how many ways can 5 people sit around a round table
```

- ArrangementCount
- OrderedChoices
- RoundTableSeatings
- TogetherArrangements
- ApartArrangements
- NotTogetherArrangements
- BlockArrangements
- AlternatingArrangements
- WordArrangements
- AlikeArrangements
- NobodyGetsOwn

If a question has a wish that Quod does not know, such as a certain seat for one person, it is not answered at all. An answer never passes over a part of what you said. Balls or flags of one colour are taken to be alike, as in school books, and the number for things that can be told apart stands beside it.

## Teams, posts and choices

```ask
committee of 2 men and 3 women from 5 men and 6 women
```

```ask
how many ways to choose 3 scoops from 10 flavours
```

- ChoiceCount
- ChoicesWithRepeats
- ScoopChoices
- GroupChoices
- ConditionedChoices
- OneOfEach
- SubsetCount
- EqualTeams
- TeamSplits

Two things decide such a question: does the order count, and may the same one be taken again? If you did not say it and it is not clear from the question, you get both numbers.

## Codes and numbers

```ask
how many license plates with 3 letters and 3 digits
```

```ask
how many 3 digit numbers with different digits
```

- CodeCount
- DigitNumbers
- DivisibleCount

A PIN may begin with 0, a number may not. How safe a password is, is in [Computers and signs](guide:computing).

## Sharing, shaking hands, being sure

```ask
how many ways to give 10 candies to 3 children
```

```ask
how many socks of 4 colours do I need to be sure of a pair
```

- HandshakeCount
- HandshakePeople
- ShareAlike
- ShareDifferent
- ShareWays
- DrawsToBeSure
- RingColourings

## Change for an amount

```ask
how many ways to make change for a dollar
```

- ChangeWays
- ChangeTable
- FrobeniusSolve
- FrobeniusNumber

For a dollar all six coins of the United States take part: 1, 5, 10, 25, 50 cents, and the dollar coin where the amount is larger. Say your own coins to change that: with quarters, dimes and nickels.

## Paths, stairs and tasks

```ask
how many paths from (0,0) to (4,4) avoiding (2,2)
```

- GridPaths
- GridPathsPicture
- GridPathsThrough
- GridWays
- DiagonalPaths
- StairWays
- DominoTilings
- TaskOrders

Pull the corner in the picture to make the grid larger. The number at each crossing is the sum of the two before it.

## Numbers as sums

```ask
partitions of 10 into distinct parts
```

```ask
how many ways to write 5 as a sum
```

- PartitionsWhere
- PartitionsWhereCount
- WaysAsSum
- CompositionList
- SetPartitions
- BracketWays
- FirstCatalanNumbers

## Young tableaux

```ask
young tableaux of shape 4, 2, 1
```

- YoungTableauCount
- YoungTableaux
- SemistandardCount
- HookLengths
- HookLengthPicture
- FerrersPicture
- ConjugatePartition

## Which rule makes this row?

```ask
recurrence of 1, 3, 7, 15, 31, 63
```

- GuessRecurrence
- NextByRecurrence
- RecurrenceHolds
- RecurrenceProof

A rule that fits the first numbers is a guess, and the answer calls it so. If you have a formula too, Quod can prove that it follows the rule for every number:

```ask
does 2^n - 1 satisfy a(n) = 2 a(n-1) + 1
```

## How far to trust it

Every small case was written out in full and counted, and the formulas agree with that. Where a formula is used, the answer names the step.

## Not there yet

- Round tables where somebody has to sit beside somebody, and seats that are fixed for one person.
- Colourings of a cube, block designs, and pictures of what comes before what.
- Chances. They are in [Chance](guide:chance), and tournaments in [Choices](guide:choices).
