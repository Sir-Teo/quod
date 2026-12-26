# Signals

For pupils, students and tinkerers with samples of a sound, a sensor or a wave.

## Which frequencies are in it?

```ask
strongest frequency in 0,1,0,-1,0,1,0,-1 sampled at 8 Hz
```

Say how many values there are in a second. Without that a frequency can only be counted in waves for each value.

- StrongestFrequency
- Spectrum
- SpectrumPlot
- SpectrumOverTime
- FrequencyResolution

`fft of 1,2,3,4` gives the bare numbers, without a factor, as MATLAB, NumPy and Excel do. `Fourier` has the other sign and divides by √n.

- FFT
- InverseFFT
- Fourier
- InverseFourier

## Windows

A piece that is cut out of a longer signal has hard edges, and they show up as frequencies that are not there. A window fades the piece in and out.

```ask
hann window with 5 values
```

- WindowValues
- WindowPlot
- SignalWindows

## Filters

```ask
butterworth low pass 1 kHz sampled at 8 kHz order 4
```

The answer shows what the filter lets through and its numbers, ready to be copied into a program. If you know what must pass and what must go, let the order be found:

```ask
low pass filter pass 1 kHz stop 2 kHz 60 dB sampled at 8 kHz
```

- FilterDesign
- FilterFor
- FilterPlot
- FilterCoefficients
- FilterResponse
- ApplyFilter
- FilterValues
- RecurrenceFilter

## Smoothing and peaks

```ask
moving median of 1,9,2,3,2 with window 3
```

The median takes a single wild value away; an average only spreads it.

- MovingAverage
- MovingMedian
- ExponentialMovingAverage
- FindPeaks
- PeakPlot

## Does it repeat? Which one is later?

```ask
delay between 0,1,2,1,0,0,0 and 0,0,0,1,2,1,0
```

- Autocorrelation
- AutocorrelationPlot
- SignalDelay
- ConvolveLists
- CircularConvolution

## Sampling

```ask
alias of 7 kHz sampled at 8 kHz
```

Samples show only waves slower than half the sampling rate. Faster ones look like slow ones, and nothing done afterwards can tell them apart.

- NyquistFrequency
- NyquistRate
- AliasFrequency
- AliasPlot
- ConverterRange
- Downsample
- Upsample

## Transforms of formulas

```ask
laplace transform of t e^-t
```

Books differ about the Fourier transform. Here F(w) is the integral of f(t) e^(i w t), divided by √(2π).

- LaplaceTransform
- InverseLaplaceTransform
- FourierTransform
- InverseFourierTransform
- FourierSeries
- WaveSeries
- ZTransform
- InverseZTransform
- TransformTable

## Other transforms of lists

- CosineTransform
- SineTransform
- HaarTransform
- InverseHaarTransform

## Not there yet

- Filters without feedback (FIR), also those of equal ripple.
- Other wavelets than that of Haar.
- Reading sound files: a signal is typed or pasted as numbers, or comes from a sound that is made here, see [Music and sound](guide:sound).
