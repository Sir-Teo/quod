# Electricity

For everybody with a battery, a resistor and a question: pupils, makers and people who repair things. Say the values with their units, in any order.

## Voltage, current, resistance, power

```ask
how much current flows through a 100 ohm resistor at 5 volts
```

```ask
how many amps is 1500 watts at 120 volts
```

Two of the four values give the other two. In the notebook `SolveFor["OhmsLaw", "r", {...}]` asks for the one you want.

- OhmsLaw
- OhmsLawInWords
- ResistorHeat

## Resistors and capacitors together

```ask
resistors 100, 220 and 330 ohm in parallel
```

```ask
total resistance of 10k + (4.7k || 2.2k)
```

`10k` is 10 kilohm and `4k7` is 4.7 kilohm. In a formula `+` means one after the other and `||` side by side.

- SeriesResistance
- ParallelResistance
- NetworkResistance
- SeriesCapacitance
- ParallelCapacitance
- VoltageDivider
- CircuitDrawing

## What is printed on a part

```ask
resistor yellow violet red gold
```

```ask
capacitor 104
```

- ResistorColors
- ResistorBands
- SMDResistor
- CapacitorCode
- PreferredValues
- NearestPreferred

## Light-emitting diodes, timers and filters

```ask
led resistor 5 v supply 2 v 20 ma
```

```ask
rc low pass 1 k 100 nf cutoff
```

- LEDResistor
- TimeConstantRC
- FullCharge
- ChargingPicture
- CutoffRC
- ResonanceLC
- Impedance
- Timer555

## Batteries

```ask
12 v 7 ah battery in wh
```

```ask
power bank 20000 mah in wh
```

- BatteryEnergy
- PowerBankEnergy
- BatteryPack
- BatteryLife

## Radio and signals

```ask
quarter wave antenna for 868 mhz
```

```ask
20 dbm in watts
```

- RadioWaveLength
- DipoleLength
- PowerOfLevel
- SineVoltage

## Charges and fields

```ask
coulomb force 1 uc and 2 uc at 10 cm
```

- CoulombForce
- FieldOfCharge
- FieldOfWire
- FieldOfCoil
- InducedVoltage

## Not there yet

- Wires and the mains. Voltage drop, wire gauges and three phases are written, but they stay off until an electrician has read them. Which cable or fuse is enough only an electrician can say, and Quod will not guess.
- A resistor for a LED of which only the colour is known.

Circuits with several sources or loops, amplifiers and transistors are in [Circuits](guide:circuits).
