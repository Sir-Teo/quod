# Fluids, steam and engines

For everybody with a pipe, a pump, a boiler or a damp cellar, and for students of heat and power.

## Water and steam

Say what you know, and ask for what you want:

```ask
enthalpy of steam at 10 bar and 250 C
```

```ask
density of water at 80 C
```

Two figures fix a state: a pressure and a temperature, or a pressure and an enthalpy. Boiling water needs one, because its temperature and its pressure belong together. If you ask for steam where only water can be, the answer says so.

A pressure counts from the vacuum. Write *gauge* or *barg* for what a gauge at the boiler shows.

```ask
properties of steam at 10 bar and 250 C
```

- WaterState
- WaterEnthalpy
- WaterEntropy
- WaterDensity
- WaterVolume
- WaterInternalEnergy
- WaterHeatCapacity
- WaterTemperature
- WaterPressure
- WaterSoundSpeed
- WaterViscosity
- WaterKinematicViscosity
- WaterSurfaceTension
- EvaporationHeat
- SaturationPressure
- SaturatedSteamEnthalpy
- BoilingWaterEnthalpy
- SteamQuality
- SaturationTemperature
- WaterCriticalPoint
- SteamState
- LiquidWaterState

All of it follows the formulas of the International Association for the Properties of Water and Steam, which power stations use too.

## A steam table of your own

```ask
steam table from 100 to 120 C
```

```ask
mark steam at 10 bar and 250 C on a T-s diagram
```

- SteamTable
- SteamDiagram

## Boilers and turbines

```ask
energy to make 10 kg of steam at 8 bar from water at 15 C
```

```ask
rankine cycle 80 bar 500 C, condenser 0.1 bar
```

- SteamMakingHeat
- SteamExpansion
- SteamThrottling
- RankineCycle
- RankineCyclePlot

## Damp air

```ask
enthalpy of air at 30 C and 60% humidity
```

```ask
cool 1000 m3/h of air at 30 C 60% to 15 C
```

The second question is that of an air conditioner: how much heat it takes away, and how much water drips from it. For the dew point and for the air in a cellar see [Heat and weather](guide:heat).

- HumidAir
- HumidAirEnthalpy
- HumidAirDensity
- HumidityRatio
- HumidityFromWetBulb
- MixHumidAir
- AirConditioning
- PsychrometricChart
- PsychrometricPoint

## Dry air and compressors

- DryAir
- AirViscosity
- AirKinematicViscosity
- AirCompression

## Water in pipes

```ask
pressure drop 3 L/s in 50 m of 40 mm pipe
```

```ask
what size pipe for 2 l/s
```

The inner diameter counts. A pipe that is sold as one inch is not one inch wide inside. If you do not name a material, the answer says which roughness it took.

- PipePressureDrop
- PipeFlow
- PipeDiameter
- PipeSpeed
- PipeCarries
- ReynoldsNumber
- FlowKind
- FrictionFactor
- PipeLossPlot
- WaterHammer
- SpeedInOtherPipe
- VenturiFlow

## Pumps and tanks

```ask
pump power 10 m3/h to 20 m
```

```ask
how much water flows out of a 1 cm hole 2 m below the surface
```

- PumpPower
- PumpSpeedLaws
- PumpSuctionHead
- WaterHead
- PressureAtBottom
- JetFromPressure
- HoleFlow
- JetSpeed
- TankDrainTime

## Engines

These are ideal engines. A real one stays below them, because of friction, of heat that is lost and of fuel that burns slowly.

```ask
otto cycle efficiency compression ratio 10
```

- OttoEfficiency
- OttoCompressionRatio
- DieselEfficiency
- BraytonEfficiency
- GasTurbine
- EngineCyclePlot

## Not there yet

- Refrigerants and refrigerators.
- Rivers and open channels.
- Networks of pipes.
