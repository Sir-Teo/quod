# Colours

For everybody who paints, prints, dresses or builds a page. Give a name, a code or three numbers, and see the colour with all its other codes.

## A colour and its codes

```ask
rgb of coral
```

```ask
hex color to rgb ff8800
```

```ask
cmyk 0 50 100 0 to hex
```

- ScreenColorFacts
- ScreenColorHex
- ColorConvert
- LabOnScreen
- ClearColorFacts
- ColorPart
- ColorFault
- ColorName
- NamedColors
- ColorSwatch
- ColorSwatches
- ColorQ

A colour is a value: `RGBColor["#ff8800"]`, `Hue[0.1]`, `GrayLevel[0.5]` and `CMYKColor[0, 0.5, 1, 0]` all stand for one, and every picture takes them.

```quod
ListPlot[{1, 4, 9, 16}, PlotStyle -> OppositeColor[RGBColor["#ff8800"]]]
```

## Can that be read?

```ask
contrast of #777777 on white
```

- ContrastRatio
- ContrastEnds
- RelativeLuminance
- LastReadableGrey
- ContrastSample
- ReadableInk
- ColorDifference
- ColorDistance
- ColorBlindView
- ColorBlindPicture

From 4.5 on, small text can be read by nearly everybody, says the rule for web pages (WCAG). A red and a green that look alike to one man in twelve are found in the same way.

## What goes together

```ask
complementary color of #336699
```

```ask
shades of blue
```

- OppositeColor
- ColorNegate
- ColorPalette
- ColorMatches
- ShadesOf
- ColorWheel
- RandomColor

There is no law about taste. What stands here are the rules of the colour wheel, with the turn that each one uses.

## Mixing

```ask
mix yellow and blue
```

```ask
how do you make brown
```

- MixColors
- ColorRecipe
- PrimaryColors
- Blend
- ColorBetween
- ColorSteps
- GradientPicture
- OverlayColor
- Lighter
- Darker

Paint and light mix in opposite ways: yellow and blue paint make green, yellow and blue light make white. The answer says which one it means.

## Colours of light

```ask
colour of 5000 K
```

```ask
colour of light at 550 nm
```

- TemperatureColor
- SpectralColor
- NoWavelength
- LampWhite
- RainbowColors
- ColorData
- ColorBar

No screen can show the pure light of a laser. Where a colour lies outside, the nearest one is drawn and that is said.

The main colours of a photo, and making it brighter or grey, are in [Pictures](guide:images).

## Not there yet

- Numbers of paint and ink such as Pantone and RAL: they belong to firms.
- Profiles of printers: a CMYK value here is the plain sum, and a print looks different.
