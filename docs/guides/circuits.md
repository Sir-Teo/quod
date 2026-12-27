# Circuits

For pupils, students and tinkerers who have a circuit with batteries, resistors, capacitors or an amplifier and want to know what flows where. Everything here is about low voltages and learning. The wires in a house are work for an electrician.

## Write a circuit

A part has a name, two nodes and a value. Nodes are the points where parts meet; `0` or `gnd` is ground. The first letter of the name says what it is: R resistor, C capacitor, L coil, V voltage source, I current source, D diode, Z Zener diode, Q transistor, U operational amplifier, S switch.

```ask
solve the circuit V1 in 0 12V; R1 in out 10k; R2 out 0 4.7k
```

You can also say how the parts lie one after the other (`+`) and side by side (`||`):

```ask
solve the circuit 12 V across 4 ohm + (6 ohm || 3 ohm)
```

A netlist from a SPICE program can be pasted as it is.

- Circuit
- CircuitReport
- CircuitDiagram
- CircuitNetlist
- ChangePart

## One voltage, one current

```ask
current through R3 if 12 V across R1 = 4 ohm + (R2 = 6 ohm || R3 = 3 ohm)
```

A current is counted from the first node of a part to its second. Below 0 it flows the other way. Two batteries and several loops are no difficulty:

```ask
voltage across R1 in V1 1 0 28V; V2 3 0 7V; R1 1 2 4ohm; R2 2 0 2ohm; R3 2 3 1ohm
```

- NodeVoltage
- NodeVoltages
- VoltageBetween
- PartVoltage
- PartCurrent
- PartPower
- SourceCurrent
- PowerBalance

If a node hangs in the air, or two sources are joined in a ring, there is no answer, and the parts at fault are named.

## The way of the textbook

```ask
mesh analysis of V1 1 0 28V; V2 3 0 7V; R1 1 2 4ohm; R2 2 0 2ohm; R3 2 3 1ohm
```

- NodeEquations
- LoopEquations
- Superposition
- TheveninEquivalent
- TheveninOfLoad
- NortonEquivalent
- BestLoad
- ResistanceBetween
- DeltaToStar
- StarToDelta

## Circuits with a name

```ask
how does a wheatstone bridge work
```

Letters instead of numbers give formulas:

```ask
transfer function of an rc low pass
```

- NamedCircuit
- CircuitTransferFunction
- CircuitImpedance
- CircuitSystem

## Sine waves and switching on

```ask
bode plot of V1 in 0 1V; R1 in out 1k; C1 out 0 1uF
```

- CircuitBodePlot
- CircuitAtFrequency
- SwitchedOn
- SwitchedOnSystem

## Diodes and transistors

They follow simple laws here: a diode blocks or takes 0.7 V, a transistor takes 0.7 V at its base and lets its gain times the base current through, until it is fully on. That is how one works out a circuit by hand; a real part differs by some tenths of a volt.

```ask
base resistor for 5 V to switch 200 mA with gain 100
```

- TransistorResistor

## Not there yet

- Signals of any shape in time, and diodes together with capacitors.
- Models of real parts, field-effect transistors, noise.
- Gates and other digital circuits. Truth tables and maps of statements are in [Logic and sets](guide:logic).
