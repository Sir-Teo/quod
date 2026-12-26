# Exercises

For pupils, for parents and for teachers: exercises about a topic, checked as you type, and sheets to print with a key.

## Get some exercises

Say what they should be about, how many, and how hard.

```ask
practice problems for quadratic equations
```

```ask
5 easy exercises on fractions with a key
```

Without a level a sheet begins easy and ends hard. There are 36 topics, from the times tables to integrals; PracticeTopics lists them.

A single times table, from 2 to 12, is a topic of its own.

```ask
practice the 7 times table
```

For one at a time, ask for one. After it say *another one like this* or *give me a harder one*, in the notebook and in the terminal; on the page there are links for that.

```ask
give me a quadratic equation to solve
```

- Practice
- PracticeWithAnswers
- OneExercise
- PracticeTopics

For a topic with a short explanation, or for a grade, see the lessons: *lesson on percentages*, *math worksheet for grade 7*.

On the page every exercise has a field. Type your answer and press Enter: it says whether it is right. **Hint** helps without giving the answer away, and **Solution** shows the whole way. The fields and buttons are not printed, so the same page is also the sheet for paper.

## The same sheet again

Every sheet has a number. The same topic, level and number give the same exercises on every device, today and in ten years, so a class can work on one sheet and a printed sheet can be marked later. Another number is another sheet.

```quod
Practice["fractions", 3, "easy", 7]
```

```quod
AnswerKey[ExerciseSheet["fractions", "easy", 7, 3]]
```

- ExerciseSheet
- AnswerKey
- ExercisesOf
- AnotherOne
- HarderOne

## What counts as right

The value and the form are two questions. `2/4` has the value of one half, but it is not in lowest terms, and that is what you are told:

```quod
CheckExercise[Exercise["simplifying fractions", "easy", 1, 1], "2/4"]
```

Any way to write a right answer counts: `x = 2 or x = 4`, `4, 2` and `{2, 4}` are the same, and so are `0,5` and `0.5`. If an answer is not right you read how it was understood, and often a value of x for which it differs. What cannot be read is never called wrong.

```quod
CheckExercise[Exercise["derivatives", "easy", 1, 1], "20x^3"]
```

- CheckExercise
- MarkSheet

## Hints and the way

Each step of a solution follows one rule, and the hint belongs to that rule. The second hint is for the second step.

```quod
HintFor[Exercise["fractions", "medium", 1, 1]]
```

```quod
SolutionOf[Exercise["fractions", "medium", 1, 1]]
```

- HintFor
- SolutionOf

## How it is made

An exercise is made backwards: the answer is chosen first, so that it comes out well, and the question is built around it. For every topic 10,000 of them were solved once more by another program. The equations have solutions that are whole numbers or simple fractions, which real problems often do not have.

## Not there yet

- Word problems, except for some about percentages, ratios and shapes.
- One sheet about several topics.
- Work in several steps where each step is checked. You can check the steps of a calculation of your own on the start page: type them one below the other.
