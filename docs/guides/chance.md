# Dice, cards and luck

For everybody who plays, bets or got a letter with a test result. Run a question to see how the cases were counted. Most of them are tried a thousand times as well.

## Coins and dice

```ask
chance of at least 2 heads in 4 flips
```

```ask
all sums of two dice
```

Two heads means exactly two, at least two means two or more. Look at the line above the answer: it says how you were understood.

- CoinChance
- FaceChance
- SumChance
- DiceSums
- RollsNeeded

## Cards and marbles

What was drawn is not put back, unless you say so.

```ask
probability of 2 aces in 5 cards
```

```ask
5 red and 3 blue marbles, draw 2, probability both red
```

- CardChance
- PokerChance
- PokerHands
- BlackjackChance
- BagChance

## Birthdays and the lottery

```ask
birthday paradox with 23 people
```

```ask
lottery 6 from 49
```

The row 1, 2, 3, 4, 5, 6 is as good as any other one. Only you may have to share the prize with more people.

- SharedBirthday
- PeopleForBirthday
- BirthdayCurve
- LotteryChance
- LotteryTable

## What a positive test means

One person in a hundred is ill. The test finds 90 % of the ill and clears 91 % of the healthy. It says yes. How worried should you be?

```ask
sensitivity 90%, specificity 91%, prevalence 1%
```

Less than most people guess, because the few false alarms come from a very large group. That is arithmetic and no advice: signs of an illness change the chance, and a doctor knows them. Pull the numbers yourself in [What a positive test means](tutorial:positive-test).

- TestMeaning
- TestAccurate
- TestTable
- TestPicture

## Try and try again

```ask
how many tries for a 95% chance with probability 1%
```

```ask
expected value of 10 at 1/6 and 0 at 5/6
```

This game brings 1.67 a round on average. If a round costs 2, you lose in the long run.

- TriesNeeded
- SuccessChance
- ExpectedValue
- ChanceAsOdds

## The bell

```ask
heights are normally distributed with mean 170 cm and sd 10 cm, what percent are taller than 185 cm
```

- NormalChance
- NormalPicture
- DistributionPicture

More about averages, spread and curves is in [Averages and chance](guide:statistics).

## Really throw

`flip a coin 10 times`, `roll 5 dice` and `draw 5 cards` do it for you. The same question gives the same throw, so that others can check it. A note says how to get another one.

- CoinFlips
- DiceRolls
- DrawCards
- ShuffledDeck
- TryOut

The tutorial [Chance and experiments](tutorial:chance) compares counting with trying.

## Not there yet

- Lotteries by their name. Their rules change, so say how many numbers are drawn from how many.
- Chances that depend on the step before, as in a board game.
