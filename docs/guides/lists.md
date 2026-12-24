# Lists

For everybody with more than one of something. A list stands in curly brackets, and most functions take the whole list in one go.

## Make one

```quod
Table[n^2, {n, 1, 10}]
```

- Range
- Table
- Array
- ConstantArray
- Subdivide
- Tuples
- Subsets
- Permutations

## Take a part

Counting starts at 1, and -1 is the last one. Behind a name you can write `list[[2]]` instead of `Part[list, 2]`.

```quod
Part[{10, 20, 30, 40}, 2]
```

```quod
Take[Range[20], -3]
```

- Part
- First
- Last
- Rest
- Most
- Take
- Drop
- Select
- Pick
- TakeWhile

## Do something with each

`#` is the place for the element, and `&` ends the small function.

```quod
Map[#^2 + 1 &, {1, 2, 3}]
```

- Map
- MapIndexed
- MapThread
- Apply
- Fold
- FoldList
- Nest
- NestList
- Accumulate
- Differences

## Sort and group

```quod
Counts[{"red", "blue", "red"}]
```

```quod
GroupBy[Range[10], EvenQ]
```

- Sort
- SortBy
- Reverse
- GroupBy
- GatherBy
- Split
- Partition
- Counts
- Tally
- DeleteDuplicates

## Two lists

```quod
Intersection[{1, 2, 3, 4}, {3, 4, 5}]
```

- Join
- Union
- Intersection
- Complement
- Riffle
- Transpose
- SubsetQ

## Name the values

`<|` and `|>` make a list in which every value has a name.

```quod
<|"apple" -> 0.40, "pear" -> 0.55|>["pear"]
```

- Association
- Keys
- Values
- Lookup
- KeySelect
- KeyMap
- Merge

In words it works too.

```ask
what do 1, 2, 3, 4 and 3, 4, 5 have in common
```

## Not there yet

- Trees, and lists that are filled in place.
- Asking a table with `Query`. Ask it in words instead: [Tables](guide:tables).
