# Formulas in programs

For everybody who has a formula and needs it in a program or a spreadsheet, or who wonders why a line of a program gives something else than school.

## A formula as a line of a program

```ask
(a + b)^2/c as python code
```

```ask
sqrt(x^2 + y^2) in excel
```

```ask
x^2/3 + 1 as a c function
```

- CodeLine
- CodeExport
- CForm
- FortranForm

Every division is written so that nothing is cut off, a power is one that the language has, and where a letter is a word of the language it gets another name, which is said.

## What was tested

Forty formulas were written in Python, NumPy, JavaScript, Java, C, C++, Go, Rust, Ruby, PHP and Perl, and in Excel's notation run with LibreOffice, and each was worked out at 1,000 points and compared with a program of many more digits. MATLAB, Fortran, R and Julia were not on that machine: their lines follow the manuals, and every answer in them says so.

A program calculates with about 16 digits. Nobody has worked out how large the error of such a line becomes in the worst case.

## Why does it say 0?

```ask
1/2 in c
```

```ask
2^10 in python
```

```ask
-7 % 3 in java
```

```ask
0.1 + 0.2 in javascript
```

- CodeValue

| What people type | What happens |
|---|---|
| `1/2` in C, Java, Go, Rust and Ruby | 0: whole numbers give a whole number |
| `2^10` in Python, C, Java and JavaScript | 8: the sign compares single bits |
| `-2^2` in Excel | 4: the minus goes first |
| `2^3^2` in Excel and MATLAB | 64: powers go from the left |
| `-7 % 3` | 2 in Python and Ruby, -1 in C, Java and JavaScript |

## Back from a program

```ask
convert x**2 + math.sin(x) from python
```

```ask
translate x**2/3 from python to c
```

- CodeImport
- CodeTranslate

The line keeps the meaning that it has in its own language, traps included.

## Things that everybody looks up

```ask
sum of a list in python
```

```ask
how do i read a file in java
```

- CodeHowTo

There are 44 such things, from a loop to the date of today, each in up to eleven languages. Every piece was run, but for two in Excel that say so.

## Not there yet

- A single If or a formula in pieces alone; inside a larger formula it works, as in `CodeLine[If[x > 0, x, -x] + 1, "C"]`.
- Whole programs, run or written for a wish of your own.
- Filters and controllers as a program.
- Formulas of Maple, Maxima and pocket calculators.
