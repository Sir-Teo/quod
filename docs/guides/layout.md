# Layout

For everybody who wants a result to look like something. Tables, grids, colours and frames, and a line of formulas under a picture.

## Tables and grids

```quod
Grid[{{"Fruit", "Price"}, {"apple", 0.40}, {"pear", 0.55}}, Frame -> All]
```

```quod
TableForm[Table[i j, {i, 1, 5}, {j, 1, 5}]]
```

- Grid
- TableForm
- MatrixForm
- Column
- Row
- Multicolumn

## Style

```quod
Style["Important", Red, Bold, 24]
```

- Style
- Framed
- Panel
- Labeled
- Highlighted

## Numbers that line up

The first number is the room for digits, the second how many stand behind the point.

```quod
PaddedForm[3.5, {6, 2}]
```

- NumberForm
- PaddedForm
- ScientificForm
- EngineeringForm
- PercentForm

## Pictures side by side

```quod
GraphicsRow[{Plot[Sin[x], {x, 0, 6}], Plot[Cos[x], {x, 0, 6}]}]
```

- GraphicsRow
- GraphicsColumn
- GraphicsGrid
- Show

## Not there yet

- Tooltips, links and turned text inside a result.
- Pages for paper with numbers and headers: that comes with the area `documents`.
