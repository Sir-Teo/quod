# Rules at work

For everybody who wants to see a simple rule at work, step by step: living cells, an ant on squares, a machine with a tape, a list that is being sorted. Every film has a slider and a button that plays it. Nothing moves before you press it, and the arrow keys go one step at a time.

## The Game of Life

```ask
game of life glider
```

```ask
what happens to the r-pentomino in the game of life
```

- GameOfLife
- LifeAt
- LifeFacts
- LifePopulation
- LifePatterns
- RandomCells

Type your own pattern as rows, with O for a living cell and a point for an empty one: `.O./..O/OOO`. Another rule is written like `B36/S23`: born with 3 or 6 neighbours, lives on with 2 or 3.

## Rows of cells

```ask
rule 30
```

- ElementaryRule
- ElementaryRuleTable
- CellularAutomaton
- RuleColumn

## Langton's ant

```ask
langton's ant
```

- LangtonAnt
- LangtonAntAt
- LangtonAntCount

## Turing machines

```ask
turing machine for binary increment
```

```ask
busy beaver 4
```

- TuringMachine
- TuringAt
- TuringResult
- TuringTable
- TuringHistory
- BusyBeaver

A machine of your own is written in rules: `A 0 -> 1 R B` says that in state A, reading 0, it writes 1, goes right and is then in state B. If a machine has not stopped after many steps, the answer says only that.

## Words that grow

```ask
fractal plant
```

- LSystem
- LSystemPicture
- LSystemWord
- LSystemWords
- LSystemLength

The same curves by their names and with their sizes are in [Curves](guide:curves).

## Sorting and searching

```ask
show quicksort on 5 2 8 1
```

```ask
binary search for 7 in 1, 3, 5, 7, 9, 11
```

- SortBySteps
- SortingFilm
- SortingAt
- CompareSorting
- SearchBySteps
- SearchFilm
- SearchAt
- SieveFilm
- SieveAt

Bubble sort, insertion sort, selection sort, quicksort, merge sort and heap sort are there. What is compared has arrows below it, and what is in its place has a line. To sort a list without looking on, see [Lists](guide:lists).

## Random walks

```ask
random walk with 100 steps
```

- RandomWalk
- RandomWalkAt
- WalkDistance
- WalkReturnChance
- WalkPlaceChance

The same number of the run is the same walk again. The chances are exact and do not come from the film.

## Can this state be reached?

```ask
can c be reached from a in a -> b, b -> c
```

- CanReach
- ReachableStates
- StatePicture
- StateFacts

If the answer is yes, you get a shortest way. If it is no, you get all states that can be reached, and no arrow leads out of them.

## The smallest machine for a pattern

```ask
smallest machine for (ab)*
```

- SmallestMachine
- SmallestMachineSize
- SmallestMachineTable
- MachineFits
- MachineFilm
- MachineAt
- SameWords

## Not there yet

- Cells that you draw by hand, and machines with several tapes or a stack.
- Sorting networks.
- Whether a program with variables can get into a state. For states with arrows it is decided.
