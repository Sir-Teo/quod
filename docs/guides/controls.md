# Sliders and buttons

For everybody who wants to move something and watch what happens. Every input works with the mouse, with a finger and with the keyboard: Tab goes to it, the arrow keys move it, and beside each slider is a field to type an exact value.

## Say it in words

```quod
a sin(x) with a slider for a from 1 to 5
```

```quod
animate sin(x + t) for t from 0 to 6
```

Without a range every other letter gets a slider from -5 to 5.

```quod
show y = m x + c with sliders for m and c
```

```quod
slider a from 0 to 10 step 2 starting at 4
```

- SlidersFor
- SliderThen
- NamedSlider

An animation begins when you press the triangle beside its slider, and not before.

## A formula that follows

The first number is where the slider begins, the second where it ends. A third one is the step.

```quod
Manipulate[Expand[(x + 1)^n], {n, 1, 8, 1}]
```

A list becomes buttons, or a menu if it is long. A first value and a name for people stand in braces before the range.

```quod
Manipulate[price (1 - rebate/100), {{price, 80, "price"}, 0, 200, 1}, {rebate, {10, 20, 30}}]
```

- Manipulate
- Animate

## A small form of your own

`DynamicModule` gives letters their first values. Inputs move them, and everything inside of `Dynamic` follows.

```quod
DynamicModule[{a = 3, b = 4}, Column[{Slider[Dynamic[a], {1, 10}], Slider[Dynamic[b], {1, 10}], Dynamic[Sqrt[a^2 + b^2]]}]]
```

A button gives letters new values: `n = n + 1`, `n++`, or several with `;` between them.

```quod
DynamicModule[{n = 0}, Column[{Button["one more", n = n + 1], Button["from the start", n = 0], Dynamic[Style[n, 32]]}]]
```

- DynamicModule
- Dynamic
- Button

## The inputs

- Slider
- Animator
- InputField
- Checkbox
- PopupMenu
- RadioButtonBar
- SetterBar

## Things that open, and links

```quod
TabView[{"question" -> "What is 7 times 8?", "answer" -> 56}]
```

- TabView
- OpenerView
- ProgressIndicator
- Hyperlink
- PaneSelector

## Ready to use

Ask for a tip calculator, a percentage calculator, a temperature converter or a click counter. Each of them is a small form as above, and *Open in notebook* shows how it is made.

```quod
tip calculator
```

- TipCalculator
- TipForm
- PercentCalculator
- TemperatureConverter
- LengthConverter
- LengthForm
- RuleOfThreeCalculator
- RightTriangleCalculator
- CircleCalculator
- SpeedCalculator
- ClickCounter

## Try a form without a screen

`ControlReplay` does what a person would do, and lists what is shown at the beginning and after each step.

```quod
ControlReplay[Manipulate[a^2, {a, 0, 5}], {a -> 3, a -> 1/2}]
```

- ControlReplay

## What stays

In a notebook the positions of a `Manipulate` and of slider cells are saved with it. A `DynamicModule` begins with its first values again. Nothing runs or moves by itself when you open a file: results that were saved are shown, and *Run all* works out the others.

## Not there yet

- Points that are pulled inside a picture of your own, and one field for two numbers. Two sliders do the same.
- One `Manipulate` or `DynamicModule` inside another.
- Clocks and timers, and results that renew themselves after some seconds.
- A film of pictures as a file.
