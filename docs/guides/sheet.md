# Sheets with formulas

For everybody who has a table with formulas, or who wants to know which formula does what. The cells are worked out in exact numbers, and a formula keeps the meaning that it has in a spreadsheet.

## A formula alone

```ask
=PMT(5%/12,360,-200000)
```

```ask
=SUMIF(A1:A5,">5") with A1:A5 = 3, 7, 9, 2, 6
```

```ask
A1=3, B1=4, C1=A1*B1
```

- SheetValue
- SheetCalculate
- SheetValues

A sheet reads `=-2^2` as 4, because the minus in front goes first there. Everywhere else in Quod `-2^2` is -4. The answer says so where it matters.

## A whole sheet

Copy the cells with their formulas, or open the file, and paste them. You see every value with its formula beside it, and what looks unusual.

```ask
check this spreadsheet
item,price,with tax
tea,3,=B2*1.2
milk,2,=B3*1.2
salt,1,1.3
bread,4,=B5*1.2
```

- SheetCheck
- SheetUses
- SheetSet
- SheetFill
- SheetCopied

In the notebook and in an answer, choose a cell of the sheet and type. Enter goes down, Tab to the right, Escape leaves the cell as it was. Everything that depends on the cell is worked out again. Undo and Redo stand below the sheet, and Ctrl+Z and Ctrl+Y do the same. Cells copied from another program can be pasted. A notebook keeps the changed sheet only when you press "Keep this in the cell".

- SheetEdit

Cells that need each other in a circle are named one by one. The check finds a number typed between formulas, a range that stops too early and a name that became a date. It cannot know what you meant.

## Which number do I need?

```ask
what must A1 be so that C1 is 100: A1=3, B1=4, C1=A1*B1
```

- SheetGoal

## Which formula is it?

```ask
what does VLOOKUP do
```

```ask
spreadsheet formula to count cells greater than 10
```

```ask
what does #REF! mean in a spreadsheet
```

- SheetHelp
- SheetRecipe
- SheetInWords
- SheetColumn
- SheetError

## Files

A sheet is opened from a file with commas, tabs or semicolons (.csv, .tsv, .txt) or from a workbook (.xlsx), and saved as .csv or .xlsx with its formulas.

- SheetOpen
- SheetSave
- SheetText
- SheetTyped
- SheetFromText
- SheetFromBook
- SheetToBook

Of a workbook the first sheet is taken. Colours, widths and the way numbers are shown are not kept, so a date in a saved workbook may need its form again.

Questions about a table without formulas are in [Tables](guide:tables).

## Where a sheet here differs

- Numbers are exact. `=ROUND(0.285*100,0)` is 29 here, and 28 in a program that calculates with rounded numbers.
- `TODAY` and random numbers are refused, because the same sheet would give another answer tomorrow.
- A date such as 3/4/2026 can be two days. It stays a text until you write 2026-04-03.

## Not there yet

- Several sheets in one book, and formulas that speak of another sheet.
- Formulas that fill several cells, pivot tables and rarer functions.
