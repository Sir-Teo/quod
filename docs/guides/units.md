# Units

For everybody between miles and kilometres, cups and grams. Write the unit behind the number, and Quod counts with it and complains when it cannot fit.

## Turn one into another

```ask
60 mph to m/s
```

```ask
350 fahrenheit to celsius
```

- UnitConvert
- ConvertTo
- CompatibleUnits
- BaseUnits

## Count with units

```ask
2 km + 300 m
```

```quod
Quantity[100, "km"]/Quantity[2, "h"]
```

- Quantity
- QuantityMagnitude
- QuantityUnit

## When it cannot fit

A length and a time have no sum. Quod says so instead of adding the numbers.

```ask refused
3 meters + 5 seconds
```

## Small and capital letters

A small m in front of the W makes it a thousandth of a watt, a large M a million watts. Quod keeps them apart.

```ask
2 MW in kW
```

## Size of clothes and shoes

```ask
uk dress size 12 in us
```

- ShoeSize
- DressSize
- ShirtSize
- RingSizeIn

There are everyday sums to try in [Units and everyday sums](tutorial:units).

## Not there yet

- Exchange rates of today. The averages of past months are there: see [Prices and pay](guide:prices).
