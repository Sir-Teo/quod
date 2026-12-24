# Expressions and patterns

For everybody who wants to change formulas and not only work them out. An expression is anything you can write down, and a pattern says which ones you mean.

## Everything has the same shape

`a + b` is short for `Plus[a, b]`. A name, then the parts in brackets: there is no other shape. A list is `List[1, 2, 3]`. Take away the name, put another one there, and the list is a sum.

```quod
{1, 2, 3} /. List -> Plus
```

```quod
Head[{1, 2}]
```

- Head
- Length
- Part
- Level
- LeafCount
- Depth

## Put something in the place of something

Read `/.` as **where**, and `->` as **becomes**.

```quod
x^2 + 1 /. x -> 5
```

- ReplaceAll
- ReplaceRepeated
- ReplacePart
- Rule
- RuleDelayed

## Say what you are looking for

`_` stands for anything. `_Integer` is any whole number, and `x_` is anything, called x from now on.

```quod
Cases[{1, a, 2.5, 7}, _Integer]
```

```quod
{f[1], g[2], f[3]} /. f[x_] -> 10 x
```

A condition comes behind `/;`, which you can read as **if**.

```quod
Cases[{3, 8, 12, 5}, n_ /; n > 6]
```

- Cases
- DeleteCases
- MatchQ
- FreeQ
- MemberQ
- Count
- Position
- FirstCase

## Longer pieces

Two underlines mean one or more, three mean any number, also none.

```quod
{1, 2, 3, 4} /. {a_, rest__} -> {rest, a}
```

- Blank
- BlankSequence
- BlankNullSequence
- Alternatives
- Except
- Repeated
- Optional

## Change the shape of a formula

```quod
Factor[x^4 - 1]
```

- Expand
- Factor
- Simplify
- FullSimplify
- Together
- Apart
- Collect
- Cancel
- TrigExpand
- TrigReduce

The tutorial [Your own functions and rules](tutorial:programs) uses all of this.

## Not there yet

- Drawing an expression as a tree.
- `Simplify` has no list of your own rules to try.
