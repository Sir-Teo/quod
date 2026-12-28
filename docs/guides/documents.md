# Notebooks and documents

For everybody who wants to keep, share or print what was calculated.

## Questions about the notebook

```quod
how do I save a notebook
```

```quod
how can I export my notebook to pdf
```

```quod
make a heading
```

```quod
table with 3 columns and 4 rows
```

- EmptyTable

## An answer as a report

Below every answer on the Ask page stands *Report*. It writes the answer as a web page, as Markdown, as LaTeX or as a notebook: how the question was read, the result and what vouches for it, the working, what was assumed, the sources, and the call that gives the same result again. That is for somebody who wants to check it.

## A beginning for your own

```quod
lab report template
```

```quod
create a notebook called Falling bodies
```

- DocumentTemplate
- NewDocument

## A document as a value

A document is a list of cells, each with its style. It can be made, changed and written with functions.

```quod
Notebook[{Cell["Falling", "Title"], Cell["How far does a stone fall in 2 seconds?", "Text"], Cell["9.81 2^2/2", "Input"]}]
```

- Notebook
- Cell
- CellGroup
- CreateDocument
- Cells
- InsertCells
- DeleteCell
- MoveCell
- DocumentOutline

## As a file

`DocumentText` gives the text of a file, `NotebookSave` writes it where the program is allowed to write. HTML, Markdown and LaTeX keep the grade of each result and the conditions it holds under.

```quod
DocumentText[Notebook[{Cell["Falling", "Title"], Cell["It *falls*.", "Text"]}], "Markdown"]
```

```quod
convert markdown to html: some **bold** words
```

- DocumentText
- DocumentOf
- NotebookSave
- NotebookOpen
- MarkdownTo

## A page without code

Under Options, in the menu of the notebook behind the three dots, *Page without code* leaves the text, the inputs and the results. The code stays in the file and comes back with the same entry. `WithoutCode` does it to a document as a value.

- WithoutCode
- WithoutResults

## Not there yet

- Pictures from a file, footnotes, page breaks and numbers beside equations.
- Templates for letters, invoices and receipts.
- Slides, style sheets of your own, and page numbers on paper.
- Several people who write in one document at the same time.
- Code that changes the notebook in which it stands. That is on purpose for now: running a cell never changes what you wrote.
- Files of Word, and `.nb` files as output. A `.wl` file opens in Mathematica.
