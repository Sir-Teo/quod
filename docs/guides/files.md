# Files and data formats

For everybody with data somewhere else. Read a table that you pasted, change its form, and write it out for another program.

## Read a text as data

```quod
ImportString["name,age\nMia,12\nBen,15", "CSV"]
```

```quod
ImportString["{\"a\": [1, 2, 3]}", "JSON"]
```

- ImportString
- ExportString
- SemanticImportString
- TabularQuestion
- TabularSummary

## Turn one form into another

```quod
ExportString[{{1, 2}, {3, 4}}, "CSV"]
```

```quod
URLEncode["salt & pepper"]
```

- ExportString
- URLEncode
- URLDecode
- Compress
- Uncompress
- ToString
- ToExpression

## Real files

In the browser Quod sees no file until you open one with **File**. On your own computer the program asks before it reads or writes.

- Import
- Export
- Get
- Put
- FileNames
- FileExistsQ
- FileFormat
- FileSize

## Names of files

```quod
FileExtension["photos/summer.jpg"]
```

- FileBaseName
- FileExtension
- DirectoryName
- FileNameJoin
- FileNameSplit

Pictures are opened, changed and measured in [Pictures](guide:images). What you can ask a pasted table is in [Tables](guide:tables). [Your own table](tutorial:table) goes from pasted text to a chart, and [Clean a table](tutorial:clean-table) mends one that is untidy.

## Not there yet

- Fetching something from the internet.
- `.mat` files of MATLAB. Its programs run: see [Programs with arrays](guide:marrays).

Spreadsheets with formulas are opened and saved as [sheets](guide:sheet).
