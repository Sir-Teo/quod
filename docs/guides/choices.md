# The best choice

For everybody who has to choose under conditions: how much of what, who does which job, what fits into the bag, which price. Where an answer is called the best, a second calculation has shown that nothing better exists.

## As much as possible under conditions

```ask
maximise 3x + 5y with x <= 4, 2y <= 12, 3x + 2y <= 18, x >= 0, y >= 0
```

- LargestUnder
- SmallestUnder
- LinearOptimization
- ConditionsTogether
- PlanPicture

You see which conditions hold you back and what one more unit of each would bring. If the conditions contradict each other, the answer names those that do.

## Packing, buying and cutting

```ask
cheapest way to buy 23 eggs in packs of 6 for 2.10 or 10 for 3.30
```

- BestPacking
- BinsFor
- CheapestPacks
- CutPlan
- FairShares
- CheapestMix
- BestProducts

## People and time

```ask
how many rounds for 8 teams if everyone plays everyone
```

- AssignJobs
- WhoWorksWhen
- CommonFreeTime
- MostTalks
- RoomsNeeded
- JobOrder
- TournamentRounds
- TeamRounds

## A project

- CriticalPath
- ProjectBars

Write each task with its days and what it waits for. You get the shortest time, and the tasks that must not be late.

## Shapes and prices

```ask
largest area with 100 m of fence
```

- LargestFence
- LargestAtWall
- LargestProduct
- SmallestSum
- BestCan
- BestTray
- BestPrice
- BestPriceBySteps
- BestOrderSize

## Which one should I take?

- CompareOptions
- CompareWeighted

The marks and the weights are yours. The answer adds them up and says how close the second one is.

## What "best" means here

- A linear plan comes with a second set of numbers that proves the limit. A small separate check multiplies it out in fractions.
- A plan in whole numbers comes from a search that was finished. If a search has to stop, the answer says "the best found".

## Not there yet

- School timetables with rooms and teachers.
- Plans with squares or cones in them beyond small ones.
- Plans with thousands of unknowns.
