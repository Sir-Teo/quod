# Tables

For everybody with a table of sales, grades or measurements. Paste it, write one line above it, and get rows, groups, gaps and charts.

## One line above the table

Copy the rows out of a spreadsheet and put your question in front. Quod looks at every column and says below the answer how it read it.

```ask
total amount per shop
date,shop,item,amount
2026-03-02,North,tea,12
2026-03-03,North,coffee,30
2026-04-04,South,tea,15
2026-04-05,South,coffee,28
2026-04-06,South,tea,22
```

A column of dates can be grouped too: write `total amount by month` in place of the first line.

- TabularStatistic
- AggregateRows
- FiguresChart

## Pick and sort

```ask
rows with age above 30
name,city,age,pay
Ann,Rome,34,30
Bob,Oslo,28,25
Cid,Rome,,41
Dora,Paris,45,38
```

Nobody knows whether Cid belongs here, because the age is missing. Run it, and a note says so. `sort by pay` and `top 2 by pay` work the same way.

- SelectRows
- PartOfRows
- TopRows
- TabularSort
- SelectColumns

## Is something wrong with it?

Look before you add up. One bad row is enough to spoil an average.

```ask
check
date,shop,item,amount
2026-03-02,North,tea,12
2026-03-02,North,tea,12
2026-03-03,Nroth,coffee,30
2026-03-04,South,tea,
2026-03-05,South,coffee,28
2026-03-06,South,tea,900
2026-03-07,North,tea,14
```

- DoubtfulValues
- MissingSummary
- SimilarSpellings
- OutlierRows
- ReplaceValues
- DeleteDuplicateRows
- DropMissingRows

[Clean a table](tutorial:clean-table) goes through all of this step by step.

## Two directions at once

```ask
pivot of total amount by shop and item
date,shop,item,amount
2026-03-02,North,tea,12
2026-03-03,North,coffee,30
2026-04-04,South,tea,15
2026-04-05,South,coffee,28
2026-04-06,South,tea,22
```

- PivotTable
- TransposeTable

## Two tables in one

Put an empty line between them. A row without a partner is left out, and you are told how many those were.

```ask
join by id
id,name
1,Ann
2,Bob
3,Cid

id,pay
1,30
3,41
4,25
```

- JoinTables
- AppendRows

## A new column

```ask
add a column total = price * amount
item,price,amount
tea,3.20,4
milk,1.10,6
```

- AddColumn
- AddDatePart
- RunningTotal

## Do two columns go together?

```ask
plot grade against hours
hours,grade
2,51
4,58
5,65
8,80
```

```ask
correlation between hours and grade
hours,grade
2,51
4,58
5,65
8,80
```

A number close to 1 says that the points lie close to a line. It does not say that one thing causes the other.

- TabularChart
- TabularCorrelation

## In a notebook

There a table can have a name, and every step stands in a cell of its own.

```quod
SelectRows[Tabular[{"city" -> {"Rome", "Oslo", "Paris"}, "rain" -> {3, 8, 5}}], {"rain", ">", 4}]
```

- Tabular
- SemanticImportString
- TabularSummary

[From a table to a chart](tutorial:table) begins there. Reading and writing files is in [Files and data formats](guide:files).

## Not there yet

- A table that is remembered: paste it again with the next question, or give it a name in the notebook.
- Questions in the language of databases, SQL.
- Example tables to practise with.
