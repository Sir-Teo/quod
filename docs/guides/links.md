# Decibels and digital transmission

For anyone who meets a dB on a box, in a course or on a mast.

## What does a decibel mean?

```ask
what is 20 dB
```

Decibels compare two things. 20 dB more is 100 times the power, and 10 times the voltage: both are true at once, so every answer names the one it means.

- DecibelFacts
- PowerRatioOf
- VoltageRatioOf
- RatioFacts
- DecibelTable
- DecibelNames

## Levels: dBm, dBµV, dBi

```ask
what is 13 dBm + 6 dB - 3 dB
```

With a letter behind it a decibel has a point of reference: 0 dBm is one milliwatt. Gains are added to a level. Two levels are two powers, and are added in watts.

- LevelFacts
- LevelTo
- LevelOfVoltage
- LevelSum

## How often does a bit go wrong?

```ask
bit error rate of QPSK at 7 dB
```

`7 dB` alone is read as Eb/N0, the energy for each **bit**. For each **symbol** write `Es/N0 = 7 dB`. The answer shows both. `simulate QPSK at 6 dB` sends random bits through random noise, counts, and compares with the formula.

- BitErrorRate
- NoiseRatioFor
- ErrorRatePlot
- SimulateErrors
- ConstellationPlot
- ModulationTable

## How much can a channel carry?

```ask
capacity of a 4 kHz channel with 20 dB SNR
```

This is a limit that nobody can beat, and no promise: real systems stay below it.

- ChannelCapacity
- NoiseRatioForRate
- BandwidthForRate
- ShannonLimit
- NoiselessRate
- NoiseRatioPerBit
- FlippedChannel
- LosingChannel

## From bits to bandwidth

```ask
bit rate of 16-QAM at 1 MBd
```

- BitsPerSymbol
- SymbolBitRate
- SymbolRateFor
- OccupiedBandwidth
- PulsePlot

## Will the radio link work?

```ask
link budget 20 dBm, 2.4 GHz, 1 km, antennas 6 dBi and 3 dBi, cable loss 2 dB, sensitivity -90 dBm
```

Every gain and loss has a line of its own. The way through empty space is the best case: walls, trees and rain take more, so leave a margin.

- LinkBudget
- LinkBudgetPlot
- LinkRange
- FreeSpaceLoss
- RadiatedPower
- FresnelRadius
- NoiseFloor
- ReceiverSensitivity
- NoiseCascade
- NoiseTemperature
- StandingWaves
- StandingWaveRatio

## Codes that repair errors

```ask
hamming code of 1011
```

The first bit is place 1, and the checks stand at the places 1, 2, 4 and 8. Some books put the data first; the answer shows that order too.

```ask
decode 0110111 with hamming(7,4)
```

- HammingEncode
- HammingDecode
- HammingTable
- ParityBit
- CodeStrength
- CodeDistance
- WordErrorRate

## Check sums

```ask
crc of 11010011101100 with 1011
```

There is no single CRC-16. `crc16 of hello` shows the usual ones side by side, and `modbus crc of 01 04 02 FF FF` the one that a device names. Bytes are written with spaces between them; anything else is a text.

- CrcRemainder
- CrcCheck
- CrcWorking
- CrcOf
- ByteChecksums

## Reed-Solomon, convolution, LDPC

```ask
reed solomon encode "hello" with 4 check bytes
```

- ReedSolomonEncode
- ReedSolomonDecode
- ConvolutionalEncode
- ViterbiDecode
- TrellisPlot
- ParityCheckTest
- BitFlipDecode
- TannerGraph

## Bits on a wire

```ask
manchester code of 10110
```

- LineCodePlot

Not there yet: channels that fade, several antennas, eye diagrams, turbo and polar codes.
