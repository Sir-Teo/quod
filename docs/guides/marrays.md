# Programs with arrays

For everybody who has written such programs at university or at work, and wants to run one without installing anything.

## Paste it and run it

Quod reads the notation of MATLAB and GNU Octave. Paste a program of several lines, or put the words *matlab code* before a short one:

```ask
matlab x = [1 2; 3 4]; y = x'
```

A line without a semicolon at its end shows its value. Plots come below the text:

```quod
ArrayProgram["x = linspace(0, 2*pi, 100);\nplot(x, sin(x)); hold on\nplot(x, cos(x), '--')\nlegend('sine', 'cosine')"]
```

Loops, conditions, functions of your own, cells, structures and functions with `@` are there. If something is missing, the program stops, and the answer names the line and the reason. It never goes on with a guess.

- ArrayProgram

A program of one line needs no word before it, if it has something that only this notation has:

```ask
x = linspace(0, 1, 5)
```

Below the output stands what each function in the program does.

- ArrayFunctionsUsed

## What does this function do?

```ask
what does repmat do in matlab
```

```ask
matlab command for the inverse of a matrix
```

```ask
list of matlab functions
```

- ArrayFunction
- ArrayFunctions
- ArrayFunctionSearch

## Go on with the result

`ArrayValue` gives the value itself, so that the rest of Quod can use it. You can also hand values in:

```quod
ArrayValue["y = x.^2;", "y", {"x" -> {1, 2, 3}}]
```

- ArrayValue

## What you should know

- Numbers have about 16 digits, as in the original. For exact results ask Quod directly: see [Numbers](guide:numbers).
- The layout of what is printed is that of Quod.
- Random numbers are drawn by Quod, so they differ from those of other programs.
- The functions were compared with NumPy where both mean the same. They were not compared with MATLAB or Octave.

## Not there yet

- Complex numbers.
- Lists of structures, tables, dates and regular expressions.
- Files, windows and input from the keyboard.
- Surfaces and other plots in three dimensions.
- Differential equations and optimization, except `fzero`.
