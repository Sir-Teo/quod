//! Signals: which frequencies are in them, filters that let some through, smoothing, peaks, and the transforms with their
//! conventions.
//!
//! Typical questions: fft of 1,2,3,4 | strongest frequency in 0,1,0,-1,0,1,0,-1 sampled at 8 Hz | butterworth low pass 1 kHz at 8 kHz |
//! moving median of 1,9,2,3,2 with window 3 | exponential moving average of 1,2,3 with alpha 0.5 | find peaks in 1,3,2,5,1 |
//! nyquist frequency of 44.1 kHz | alias of 7 kHz sampled at 8 kHz | hann window with 5 values
//! Truth: SciPy 1.18.1 and NumPy for transforms, windows, filters and correlations; SymPy for the pairs of transforms
//! Traps: three conventions of the Fourier transform; amplitude, not power; places counted from 1; a filter needs the rate;
//! half the sampling rate; windows for filters and for spectra differ by one value; a filter starts from rest
//! Later: filters of equal ripple and other FIR filters, other wavelets, filters that adapt, filter banks
#![forbid(unsafe_code)]
use quod_area::{Area, Basis::{Exact, Machine}, Entry};
mod filter;
mod fourier;
mod read;
mod transforms;

const SCIPY: &str = "compared with SciPy 1.18.1, scipy.signal";
const FFT: &str = "J. Cooley and J. Tukey (1965); compared with NumPy, numpy.fft";
const SHANNON: &str = "C. Shannon, Communication in the Presence of Noise (1949)";
const OPPENHEIM: &str = "A. Oppenheim and R. Schafer, Discrete-Time Signal Processing";
const WL: &str = "the convention of the Wolfram Language; compared with SymPy 1.14";
/// Words between a wish and its values.
macro_rules! of { () => { " [(of|for|in|on|from|to)] [the] [(signal|samples|list|values|data|numbers)] [:] " } }
/// How fast the values follow each other.
macro_rules! at_rate { () => { " (sampled at|at a sampling rate of|with sampling rate|with a sampling rate of|at a sample rate of|with sample rate|with a sample rate of|sample rate|sampling rate|fs =|fs|at) {rate} [(sampling rate|sample rate)]" } }

pub const AREA: Area = Area::new("signals", "Signals and transforms", &[
    // ---------- what people type ----------
    Entry::kind("Samples", "values that follow each other in even steps: 1, 2, 3, 4 or a TimeSeries", read::is_samples).read(read::samples).said(read::said_samples).samples(&[("1, 2, 3, 4", "{1, 2, 3, 4}"), ("[0.5 1 0]", "{1/2, 1, 0}")]),
    Entry::kind("TwoLists", "two lists of numbers: 1, 2, 3 and 4, 5", read::is_two).read(read::two).said(|e| e.args().iter().map(read::said_samples).collect::<Vec<_>>().join(" and ")).samples(&[("1, 2, 3 and 4, 5", "{{1, 2, 3}, {4, 5}}"), ("{1, 2} and {3, 4}", "{{1, 2}, {3, 4}}")]),
    Entry::kind("SamplingRate", "how many values there are in a second: 8 kHz, 44100, 100 Hz", |e| read::per_second(e).is_some_and(|r| r >= 0.0)).read(|t| quod_area::unit::read(t.trim()).or_else(|| quod_area::unit::exact(t.trim())).filter(|e| read::per_second(e).is_some_and(|r| r > 0.0))).said(|e| read::per_second(e).filter(|r| *r > 0.0).map_or("an unknown rate".into(), read::said_hertz)).samples(&[("8 kHz", "Quantity[8, \"kHz\"]"), ("44100", "44100")]),
    Entry::kind("FilterType", "low pass, high pass, band pass or band stop", read::is_type).read(read::type_of).samples(&[("low-pass", "\"low pass\""), ("notch", "\"band stop\"")]),
    Entry::kind("FilterKind", "butterworth, chebyshev or chebyshev 2", read::is_kind).read(read::kind_of).samples(&[("butterworth", "\"butterworth\""), ("chebyshev type 2", "\"chebyshev 2\"")]),
    Entry::kind("FilterEdges", "the edge of a filter, 1 kHz, or the two of a band, 300 Hz to 3 kHz", read::is_edges).read(read::edges).said(read::said_edges).samples(&[("1 kHz", "Quantity[1, \"kHz\"]"), ("300 to 3400 Hz", "{Quantity[300, \"Hz\"], Quantity[3400, \"Hz\"]}")]),
    Entry::kind("WindowShape", "the name of a window: hann, hamming, blackman, flat top", fourier::is_window).read(fourier::window).samples(&[("hanning", "\"hann\""), ("flat top", "\"flat top\"")]),
    Entry::kind("FilterWish", "a filter in one line: butterworth low pass 1 kHz sampled at 8 kHz, order 4", |e| matches!(e.head_name(), Some("FilterDesign" | "FilterFor" | "LinearSystem"))).read(read::wish).said(read::said_wish).short(read::said_wish)
        .samples(&[
            ("butterworth low pass filter of order 4, 1 kHz, sampled at 8 kHz", "FilterDesign[\"low pass\", Quantity[1, \"kHz\"], Quantity[8, \"kHz\"], 4, \"butterworth\"]"), ("second order high-pass filter 50 Hz fs 1000 Hz", "FilterDesign[\"high pass\", Quantity[50, \"Hz\"], Quantity[1000, \"Hz\"], 2, \"butterworth\"]"), ("notch filter 49 to 51 Hz fs 1000 Hz", "FilterDesign[\"band stop\", {Quantity[49, \"Hz\"], Quantity[51, \"Hz\"]}, Quantity[1000, \"Hz\"], 4, \"butterworth\"]"),
            ("low pass filter pass 1 kHz stop 2 kHz 60 dB sampled at 8 kHz", "FilterFor[\"low pass\", Quantity[1, \"kHz\"], Quantity[2, \"kHz\"], Quantity[8, \"kHz\"], Attenuation -> 60]"),
        ]).cards(&[("What it lets through", "FilterPlot[#]"), ("Its numbers", "FilterCoefficients[#]")]),
    // ---------- frequencies ----------
    Entry::run("FFT[data: Samples] -> List", "the discrete Fourier transform as most programs have it: X(k) is the sum of x(j) e^(-2πi j k/n), without a factor", Exact, fourier::dft).cite(FFT)
        .cards(&[("How strong each frequency is", "SpectrumPlot[data]")])
        .ask(&[concat!("[(what is|find|compute|calculate)] [the] (fft|dft|fast fourier transform|discrete fourier transform|discrete-fourier-transform|discrete-fourier transform)", of!(), "{data}")])
        .examples(&[("fft of 1,2,3,4", "{10, -2 + 2 I, -2, -2 - 2 I}"), ("FFT[{1, 0, 0}]", "{1, 1, 1}"), ("dft of 0, 1, 0, 0, 0, 0, 0, 0", "{1, (1 - I)/Sqrt[2], -I, -(1 + I)/Sqrt[2], -1, (I - 1)/Sqrt[2], I, (1 + I)/Sqrt[2]}"), ("Im[FFT[{1, 2, 3, 4, 5, 6, 7}]]", "{0, 7.267824888003, 2.791156861088, 0.798852160366, -0.798852160366, -2.791156861088, -7.267824888003}")]),
    Entry::run("InverseFFT[data: List] -> List", "the values whose FFT this is, with the factor 1/n", Machine, fourier::inverse_dft).cite(FFT)
        .laws(&["InverseFFT[{Plus @@ data}] == {N[Plus @@ data]}"])
        .ask(&["(ifft|inverse fft|inverse dft|inverse discrete fourier transform|inverse fast fourier transform) [of] {data}"])
        .examples(&[("InverseFFT[{10, -2 + 2 I, -2, -2 - 2 I}]", "{1, 2, 3, 4}"), ("InverseFFT[{}]", "refused not empty")]),
    Entry::known("Fourier[data: List] -> List", "the discrete Fourier transform with the plus sign and the factor 1/√n, as in the Wolfram Language").examples(&[("Round[Fourier[{1, 1, 1, 1}]]", "{2, 0, 0, 0}")]),
    Entry::known("InverseFourier[data: List] -> List", "the values whose Fourier this is").examples(&[("Round[InverseFourier[{2, 0, 0, 0}]]", "{1, 1, 1, 1}")]),
    Entry::run("StrongestFrequency[data: Samples, rate: SamplingRate = 0] -> Findings", "the frequency with the highest peak in a signal, also between the steps of the FFT", Machine, fourier::strongest).cite(OPPENHEIM)
        .cards(&[("How strong each frequency is", "SpectrumPlot[data, rate]")])
        .ask(&[
            concat!("(strongest frequency|dominant frequency|main frequency|peak frequency|loudest frequency|fundamental frequency|frequency)", of!(), "{data}", at_rate!()), concat!("(strongest frequency|dominant frequency|main frequency|peak frequency|loudest frequency)", of!(), "{data}"),
            concat!("(which|what) frequency is (strongest|the strongest|dominant|loudest|in|there) [in] [the] [(signal|samples|values|data)] {data}", at_rate!()),
        ])
        .examples(&[("strongest frequency in 0,1,0,-1,0,1,0,-1 sampled at 8 Hz", "StrongestFrequency[{0, 1, 0, -1, 0, 1, 0, -1}, Quantity[8, \"Hz\"]]"), ("Lookup[Last[StrongestFrequency[{0, 1, 0, -1, 0, 1, 0, -1}, Quantity[8, \"Hz\"]]], \"Frequency\"]", "Quantity[2, \"Hz\"]"), ("StrongestFrequency[{3, 3, 3, 3, 3, 3, 3, 3}]", "refused does not change"), ("StrongestFrequency[{1, 2, 1}]", "refused At least 8")]),
    Entry::run("Spectrum[data: Samples, rate: SamplingRate = 0, window: WindowShape = \"rectangular\"] -> Tabular", "the amplitude of every frequency from 0 to half the sampling rate, as a table", Machine, fourier::spectrum).cite(FFT)
        .cards(&[("Picture", "SpectrumPlot[data, rate, window]")])
        .ask(&[concat!("(spectrum|amplitude spectrum|frequency spectrum|frequency content)", of!(), "{data}"), concat!("(what|which) frequencies are in [the] [signal] {data}", at_rate!()), concat!("(spectrum|amplitude spectrum|frequency spectrum|frequencies|frequency content)", of!(), "{data}", at_rate!()), concat!("(spectrum|amplitude spectrum|frequency spectrum)", of!(), "{data}", at_rate!(), " with [(a|the)] {window} [window]")])
        .examples(&[("spectrum of 1,0,-1,0 sampled at 4 Hz", "Spectrum[{1, 0, -1, 0}, Quantity[4, \"Hz\"]]"), ("Round[Normal[TableColumn[Spectrum[{1, 0, -1, 0}, 4], \"amplitude\"]]]", "{0, 1, 0}")]),
    Entry::run("SpectrumPlot[data: Samples, rate: SamplingRate = 0, window: WindowShape = \"rectangular\"] -> Drawing", "how strong each frequency of a signal is, as a picture", Machine, fourier::spectrum_plot).cite(FFT)
        .examples(&[("SpectrumPlot[{1, 0, -1, 0}, 4]", "SpectrumPlot[{1, 0, -1, 0}, 4]"), ("SpectrumPlot[{0, 0, 0}]", "refused 0 everywhere")]),
    Entry::run("SpectrumOverTime[data: Samples, rate: SamplingRate = 0, part: Integer = 0] -> Drawing", "a spectrogram: which frequencies are heard when", Machine, fourier::spectrogram).cite(OPPENHEIM)
        .ask(&[concat!("(spectrogram|short time fourier transform|stft|sonogram)", of!(), "{data}"), concat!("(spectrogram|short time fourier transform|stft|sonogram)", of!(), "{data}", at_rate!())])
        .examples(&[("spectrogram of 0,1,0,-1,0,1,0,-1,0,1,0,-1", "SpectrumOverTime[{0, 1, 0, -1, 0, 1, 0, -1, 0, 1, 0, -1}]"), ("SpectrumOverTime[{1, 2, 3}, 0, 4]", "refused no more than the 3")]),
    Entry::run("CosineTransform[data: Samples, type: Integer = 2] -> List", "the discrete cosine transform, kinds 1 to 4, with the factor 1/√n for kind 2", Machine, |cx, a| fourier::waves(cx, a, false)).cite("N. Ahmed, T. Natarajan and K. Rao (1974); compared with SciPy 1.18.1, scipy.fft")
        .taken("the factors are those of FourierDCT in the Wolfram Language")
        .ask(&[concat!("(dct|discrete cosine transform|cosine transform)", of!(), "{data}")]).examples(&[("dct of 1,2,3,4", "{5, -1.577161014949, 0, -0.112085382292}"), ("CosineTransform[{1, 2, 3, 4, 0.5}, 1]", "{6.894291116569, -0.823223304703, -1.59099025767, 1.176776695297, -1.59099025767}"), ("CosineTransform[{1, 2, 3, 4, 0.5}, 3]", "{6.560456655056, -3.094910419295, -1.788854382, 1.607371599045, -1.047995475306}"), ("CosineTransform[{1, 2, 3, 4, 0.5}, 4]", "{4.291337885648, -3.222483316832, 0.22360679775, 0.493422048293, -1.075432520524}"), ("CosineTransform[{1, 2, 3}, 5]", "refused four kinds")]),
    Entry::run("SineTransform[data: Samples, type: Integer = 2] -> List", "the discrete sine transform, kinds 1 to 4, with the factor 1/√n for kind 2", Machine, |cx, a| fourier::waves(cx, a, true)).cite("compared with SciPy 1.18.1, scipy.fft").taken("the factors are those of FourierDST in the Wolfram Language")
        .ask(&[concat!("(dst|discrete sine transform|sine transform)", of!(), "{data}")]).examples(&[("SineTransform[{1, 2, 3, 4}]", "{3.266407412191, -1.414213562373, 1.352990250365, -1}"), ("SineTransform[{1, 2, 3, 4, 0.5}, 1]", "{5.165063509461, -0.75, -0.866025403784, 1.25, -0.834936490539}"), ("SineTransform[{1, 2, 3, 4, 0.5}, 3]", "{7.124885850896, 0.927556774978, -1.56524758425, 1.730802438523, -1.783245064396}"), ("SineTransform[{1, 2, 3, 4, 0.5}, 4]", "{4.581258734089, 2.200595125508, -1.56524758425, 1.379116951383, -0.259780559964}")]),
    Entry::run("HaarTransform[data: Samples] -> List", "the simplest wavelet transform: averages and differences of neighbours, again and again", Machine, |cx, a| fourier::haar(cx, a, false)).cite("A. Haar (1910); checked by its inverse")
        .ask(&[concat!("(haar transform|haar wavelet transform|haar wavelet|wavelet transform|discrete wavelet transform)", of!(), "{data}")]).examples(&[("haar transform of 1,2,3,4", "{5, -2, -0.7071067812, -0.7071067812}"), ("HaarTransform[{1, 2, 3}]", "refused needs 2, 4, 8")]),
    Entry::run("InverseHaarTransform[data: Samples] -> List", "the values whose Haar transform this is", Machine, |cx, a| fourier::haar(cx, a, true)).cite("A. Haar (1910); checked by its inverse").examples(&[("InverseHaarTransform[HaarTransform[{1, 2, 3, 4}]]", "{1, 2, 3, 4}")]),
    // ---------- windows ----------
    Entry::run("WindowValues[window: WindowShape, n: Integer] -> List", "the values of a window: numbers that let a piece of a signal fade in and out", Machine, fourier::window_values).cite(SCIPY)
        .cards(&[("Picture", "WindowPlot[window]"), ("Other windows", "SignalWindows[]")])
        .ask(&["{window} window (with|of length|of size|of|for) {n} [(points|values|samples)]", "{n} point {window} window"])
        .examples(&[("hann window with 5 values", "{0, 0.5, 1, 0.5, 0}"), ("WindowValues[\"hamming\", 3]", "{0.08, 1, 0.08}"), ("WindowValues[\"blackman harris\", 5]", "{0.00006, 0.21747, 1, 0.21747, 0.00006}"), ("WindowValues[\"hann\", 0]", "refused A window has")]),
    Entry::run("WindowPlot[window: WindowShape] -> Drawing", "the shape of a window", Machine, fourier::window_plot).cite(SCIPY).ask(&["(plot|draw|show) [(a|the)] {window} window", "{window} window"]).examples(&[("draw a hamming window", "WindowPlot[\"hamming\"]")]),
    Entry::run("SignalWindows[] -> Any", "the windows that are known, and what each is good for", Exact, fourier::window_table).cite(OPPENHEIM).ask(&["(window functions|types of windows for fft|which window for fft|fft windows|list of window functions|which window should i use for an fft|what window should i use for an fft|best window for fft)"]).examples(&[("window functions", "SignalWindows[]")]),
    // ---------- filters ----------
    Entry::run("FilterDesign[type: FilterType, edge: FilterEdges, rate: SamplingRate, order: Integer = 4, kind: FilterKind = \"butterworth\", Ripple -> Number = 1, Attenuation -> Number = 40] -> LinearSystem", "a digital filter that lets some frequencies through and blocks the others, as a row of parts of the second order", Machine, filter::design).cite(SCIPY)
        .cards(&[("What it lets through", "FilterPlot[#]"), ("Its numbers", "FilterCoefficients[#]")])
        .examples(&[
            ("butterworth low pass 1 kHz sampled at 8 kHz order 2", "FilterDesign[\"low pass\", Quantity[1, \"kHz\"], Quantity[8, \"kHz\"], 2, \"butterworth\"]"),
            ("FilterDesign[\"low pass\", Quantity[1, \"kHz\"], Quantity[8, \"kHz\"], 2][[1, 2]]", "{{0.0976310729, 0.1952621459, 0.0976310729, 1, -0.9428090416, 0.3333333333}}"), ("FilterDesign[\"low pass\", Quantity[5, \"kHz\"], Quantity[8, \"kHz\"]]", "refused half the sampling rate"),
            ("low pass filter 100 Hz", "refused how many values there are in a second"), ("60 Hz notch filter sampled at 500 Hz", "FilterDesign[\"band stop\", Quantity[60, \"Hz\"], Quantity[500, \"Hz\"], 4, \"butterworth\"]"), ("FilterDesign[\"band pass\", Quantity[1, \"kHz\"], Quantity[8, \"kHz\"]]", "refused has two edges"), ("FilterDesign[\"low pass\", Quantity[1, \"kHz\"], Quantity[8, \"kHz\"], 40]", "refused from 1 to 20"),
        ]),
    Entry::run("FilterFor[type: FilterType, pass: FilterEdges, stop: FilterEdges, rate: SamplingRate, kind: FilterKind = \"butterworth\", Ripple -> Number = 1, Attenuation -> Number = 40] -> LinearSystem", "the smallest filter that keeps the one part and blocks the other, by the loss in dB that is allowed and demanded", Machine, filter::demand).cite(SCIPY)
        .cards(&[("What it lets through", "FilterPlot[#]"), ("Its numbers", "FilterCoefficients[#]")])
        .examples(&[("Length[FilterFor[\"low pass\", Quantity[1, \"kHz\"], Quantity[2, \"kHz\"], Quantity[8, \"kHz\"]][[1, 2]]]", "3"), ("Length[FilterFor[\"low pass\", Quantity[1, \"kHz\"], Quantity[2, \"kHz\"], Quantity[8, \"kHz\"], \"chebyshev\"][[1, 2]]]", "2"), ("Lookup[Last[FilterResponse[FilterFor[\"low pass\", Quantity[1, \"kHz\"], Quantity[2, \"kHz\"], Quantity[8, \"kHz\"]], Quantity[2, \"kHz\"]]], \"in dB\"]", "-40.06525684"), ("FilterFor[\"low pass\", Quantity[2, \"kHz\"], Quantity[1, \"kHz\"], Quantity[8, \"kHz\"]]", "refused keeps what is slower"), ("FilterFor[\"low pass\", Quantity[1000, \"Hz\"], Quantity[1001, \"Hz\"], Quantity[8, \"kHz\"]]", "refused at most 20")]),
    Entry::run("FilterPlot[filter: LinearSystem] -> Drawing", "how much of each frequency a filter lets through, in dB", Machine, filter::plot).cite(SCIPY).examples(&[("FilterPlot[FilterDesign[\"low pass\", Quantity[1, \"kHz\"], Quantity[8, \"kHz\"]]]", "FilterPlot[FilterDesign[\"low pass\", Quantity[1, \"kHz\"], Quantity[8, \"kHz\"]]]")]),
    Entry::run("FilterCoefficients[filter: LinearSystem] -> Any", "the numbers of a filter to copy into a program, one row for each part of the second order", Exact, filter::table).cite("the numbers are those of the filter").examples(&[("FilterCoefficients[FilterDesign[\"high pass\", Quantity[20, \"Hz\"], Quantity[8, \"kHz\"], 1]]", "FilterCoefficients[FilterDesign[\"high pass\", Quantity[20, \"Hz\"], Quantity[8, \"kHz\"], 1]]")]),
    Entry::run("FilterResponse[filter: LinearSystem, frequency: SamplingRate] -> Findings", "how much of one frequency a filter lets through", Machine, filter::response).cite(SCIPY)
        .examples(&[("Lookup[Last[FilterResponse[FilterDesign[\"low pass\", Quantity[1, \"kHz\"], Quantity[8, \"kHz\"]], Quantity[1, \"kHz\"]]], \"in dB\"]", "-3.0102999566"), ("FilterResponse[FilterDesign[\"low pass\", Quantity[1, \"kHz\"], Quantity[8, \"kHz\"]], Quantity[5, \"kHz\"]]", "refused half the sampling rate")]),
    Entry::run("ApplyFilter[data: Samples, filter: LinearSystem] -> Any", "a signal after a filter, starting from rest", Machine, filter::apply).cite("compared with SciPy 1.18.1, sosfilt").examples(&[("ApplyFilter[{1, 0, 0}, FilterDesign[\"low pass\", Quantity[1, \"kHz\"], Quantity[8, \"kHz\"], 2]]", "{0.0976310729, 0.2873096041, 0.3359654745}")]),
    Entry::means("FilterValues[data: Samples, type: FilterType, edge: FilterEdges, rate: SamplingRate, order: Integer = 4] -> Any", "a list of values after a Butterworth filter", "ApplyFilter[data, FilterDesign[type, edge, rate, order]]").cite("compared with SciPy 1.18.1, sosfilt")
        .cards(&[("What the filter lets through", "FilterPlot[FilterDesign[type, edge, rate, order]]")])
        .ask(&[concat!("(apply|run|use) [a] {type} [filter] (at|of|with cutoff) {edge} (to|on) {data}", at_rate!()), concat!("{type} filter {data} (at|with cutoff|with a cutoff of) {edge}", " (sampled at|with sampling rate|fs) {rate}")])
        .examples(&[("apply a low pass filter at 10 Hz to 1,0,0,0 sampled at 100 Hz", "FilterValues[{1, 0, 0, 0}, \"low pass\", Quantity[10, \"Hz\"], Quantity[100, \"Hz\"]]")]),
    Entry::run("RecurrenceFilter[coefficients: TwoLists, data: Samples] -> List", "a filter by its own rule: {{a0, a1, ...}, {b0, b1, ...}} for a0 y(n) + a1 y(n-1) + ... = b0 x(n) + b1 x(n-1) + ...", Exact, filter::recurrence).cite(OPPENHEIM)
        .examples(&[("RecurrenceFilter[{{1, -1/2}, {1}}, {1, 0, 0, 0}]", "{1, 1/2, 1/4, 1/8}"), ("RecurrenceFilter[{{0, 1}, {1, 2}}, {1, 2}]", "refused must not be 0")]),
    // ---------- smoothing and peaks ----------
    Entry::run("MovingMedian[data: Samples, window: Integer] -> List", "the middle value of each group of neighbours, which takes single wild values away", Exact, fourier::moving_median).cite("J. Tukey, Exploratory Data Analysis (1977)")
        .ask(&["(moving median|running median|rolling median|median filter) (of|for|on) {data} [(with|using|and)] [the] (window|window of|window size|width|length|size|period|n =) {window}", "{window} point (moving median|running median|rolling median|median filter) (of|for|on) {data}"])
        .examples(&[("moving median of 1,9,2,3,2 with window 3", "{2, 3, 2}"), ("MovingMedian[{1, 4, 2, 8}, 2]", "{5/2, 3, 5}"), ("MovingMedian[{1, 2}, 3]", "refused from 1 to 2")]),
    Entry::run("ExponentialMovingAverage[data: Samples, weight: Number] -> List", "each new value counts with this weight, and what came before with the rest; it starts with the first value", Exact, fourier::exponential_average).cite("NIST/SEMATECH e-Handbook of Statistical Methods, 6.4.3")
        .ask(&["(exponential moving average|exponentially weighted moving average|exponential smoothing|ema|ewma) (of|for|on) {data} [(with|using|and)] [the] (alpha|weight|alpha =|alpha of|weight of|weight =|smoothing factor|smoothing factor of) {weight}"])
        .examples(&[("exponential moving average of 1,2,3 with alpha 0.5", "{1, 3/2, 9/4}"), ("ExponentialMovingAverage[{1, 2}, 2]", "refused between 0 and 1")]),
    Entry::known("MovingAverage[data: Samples, window: Integer] -> List", "the average of each group of neighbours")
        .ask(&["[(simple|calculate the|find the)] (moving average|running average|rolling average|rolling mean|sliding average) (of|for|on) {data} [(with|using|and)] [the] (window|window of|window size|width|length|size|period|n =) {window}", "{window} (point|day|period|term|month|week) [simple] (moving average|running average|rolling average|rolling mean) (of|for|on) {data}"])
        .examples(&[("3 point moving average of 1,2,3,4,5", "{2, 3, 4}"), ("moving average of 2,4,6,8 with window 2", "{3, 5, 7}")]),
    Entry::run("FindPeaks[data: Samples, height: Number = 0] -> List", "the values that are higher than both neighbours, each with its place; with a height only those that stand out by so much", Exact, fourier::peaks).cite("compared with SciPy 1.18.1, find_peaks and its prominence")
        .cards(&[("Picture", "PeakPlot[data, height]")])
        .ask(&["(find peaks|find the peaks|find all peaks|peaks|local maxima|peak detection|local peaks) (in|of|for) [the] [(signal|list|values|data|samples)] [:] {data}"])
        .examples(&[("find peaks in 1,3,2,5,1", "{{2, 3}, {4, 5}}"), ("FindPeaks[{1, 3, 2, 5, 1}, 2]", "{{4, 5}}"), ("FindPeaks[{0, 2, 1, 3, 1, 5, 4, 4.5, 0}, 2]", "{{4, 3}, {6, 5}}"), ("FindPeaks[{1, 2, 3}]", "{}"), ("FindPeaks[{0, 2, 2, 2, 0}]", "{{3, 2}}")]),
    Entry::run("PeakPlot[data: Samples, height: Number = 0] -> Drawing", "the values as a line with their peaks marked", Machine, fourier::peak_plot).cite("the peaks are those of FindPeaks").examples(&[("PeakPlot[{1, 3, 2, 5, 1}]", "PeakPlot[{1, 3, 2, 5, 1}]")]),
    // ---------- likeness ----------
    Entry::run("Autocorrelation[data: Samples, shift: Integer = 1] -> Number", "how much the values are like themselves some steps later, from -1 to 1", Machine, fourier::auto).cite("G. Box and G. Jenkins, Time Series Analysis; compared with NumPy")
        .cards(&[("For every shift", "AutocorrelationPlot[data]")])
        .ask(&[concat!("(autocorrelation|auto-correlation|auto correlation|serial correlation|acf)", of!(), "{data}"), concat!("(autocorrelation|auto-correlation|auto correlation|serial correlation|acf)", of!(), "{data} [(at|for|with)] (lag|shift|lag =) {shift}")])
        .examples(&[("autocorrelation of 1,2,3,4,5 at lag 1", "0.4"), ("Autocorrelation[{1, 2, 3, 4, 5}, 2]", "-0.1"), ("Autocorrelation[{1, 2, 3, 4, 5}, 0]", "1"), ("Autocorrelation[{2, 2, 2}]", "refused All values are equal"), ("Autocorrelation[{1, 2, 3}, 3]", "refused below 3")]),
    Entry::run("AutocorrelationPlot[data: Samples] -> Drawing", "how much the values are like themselves after each number of steps", Machine, fourier::auto_plot).cite("G. Box and G. Jenkins, Time Series Analysis")
        .ask(&[concat!("(autocorrelation plot|acf plot|correlogram)", of!(), "{data}"), concat!("(plot|draw|show) the (autocorrelation|acf|correlogram)", of!(), "{data}")]).examples(&[("AutocorrelationPlot[{1, 2, 3, 4, 5}]", "AutocorrelationPlot[{1, 2, 3, 4, 5}]")]),
    Entry::run("SignalDelay[signals: TwoLists, rate: SamplingRate = 0] -> Findings", "by how much one signal comes later than the other, where they match best", Machine, fourier::delay).cite("compared with NumPy, correlate")
        .ask(&["(delay|time delay|shift|lag|time shift) between [the] [(signals|lists)] {signals}", "(delay|time delay|shift|lag|time shift) between [the] [(signals|lists)] {signals} (sampled at|at a sampling rate of|with sampling rate|fs) {rate}", "(cross correlation|cross-correlation|crosscorrelation) (of|between) {signals}"])
        .examples(&[("delay between 0,1,2,1,0,0,0 and 0,0,0,1,2,1,0", "SignalDelay[{{0, 1, 2, 1, 0, 0, 0}, {0, 0, 0, 1, 2, 1, 0}}]"), ("Lookup[Last[SignalDelay[{{0, 1, 2, 1, 0, 0, 0}, {0, 0, 0, 1, 2, 1, 0}}]], \"Shift\"]", "2"), ("SignalDelay[{{1, 1, 1}, {1, 2, 3}}]", "refused not all equal")]),
    Entry::run("ConvolveLists[lists: TwoLists] -> List", "the convolution of two lists, with all overlaps", Exact, fourier::convolve).cite("compared with NumPy, convolve")
        .ask(&["[(what is|find|compute|calculate)] [the] [discrete] convolution of [the] [lists] {lists}", "convolve {lists}"])
        .examples(&[("convolution of 1,2 and 1,1", "{1, 3, 2}"), ("convolve 1,2,3 and 0,1,0.5", "{0, 1, 5/2, 4, 3/2}")]),
    Entry::known("ListConvolve[kernel: List, data: List] -> List", "the convolution of two lists only where the kernel fits").examples(&[("ListConvolve[{1, 1}, {1, 2, 3}]", "{3, 5}")]),
    Entry::known("ListCorrelate[kernel: List, data: List] -> List", "the sums of products with a pattern that is moved along a list").examples(&[("ListCorrelate[{1, 2}, {1, 2, 3}]", "{5, 8}")]),
    // ---------- sampling ----------
    Entry::run("NyquistFrequency[rate: SamplingRate] -> Frequency", "half the sampling rate: only waves slower than this are seen at their right place", Exact, filter::nyquist).cite(SHANNON)
        .examples(&[("nyquist frequency of 44.1 kHz", "Quantity[441/20, \"kHz\"]"), ("NyquistFrequency[44100]", "Quantity[22050, \"Hz\"]"), ("NyquistFrequency[0]", "refused above 0")])
        .ask(&["[(what is|find)] [the] (nyquist frequency|nyquist limit) (of|for|at) [a] [(sampling rate|sample rate)] [of] {rate}", "highest frequency [that can be recorded] (at|with) [a] (sampling rate|sample rate) [of] {rate}"]),
    Entry::means("NyquistRate[frequency: Frequency] -> Frequency", "the sampling rate that must be exceeded to record waves up to this frequency: twice as much", "2 frequency").cite(SHANNON)
        .examples(&[("NyquistRate[Quantity[20, \"kHz\"]]", "Quantity[40, \"kHz\"]")])
        .ask(&["[(what is|find)] [the] (nyquist rate|minimum sampling rate|minimum sample rate|needed sampling rate|lowest sampling rate) (of|for|to record|to sample) [(a|an)] {frequency} [(signal|tone|wave)]", "(what|which) (sampling rate|sample rate) do i need (for|to record|to sample) [(a|an)] {frequency} [(signal|tone|wave)]"]),
    Entry::run("AliasFrequency[frequency: Frequency, rate: SamplingRate] -> Findings", "where a wave turns up after sampling: a fast one can look like a slow one", Exact, filter::alias).cite(SHANNON)
        .cards(&[("The two waves", "AliasPlot[frequency, rate]")])
        .ask(&["(alias|aliased frequency|alias frequency|aliasing) (of|for) [(a|an)] {frequency} [(tone|signal|wave|sine)] (sampled at|at a sampling rate of|at a sample rate of|with sampling rate|when sampled at|at) {rate}", "(what does|how does|what frequency does) [(a|an)] {frequency} [(tone|signal|wave|sine)] (look like|look|appear as|appear) (sampled at|at a sampling rate of|when sampled at) {rate}"])
        .examples(&[("alias of 7 kHz sampled at 8 kHz", "AliasFrequency[Quantity[7, \"kHz\"], Quantity[8, \"kHz\"]]"), ("Lookup[Last[AliasFrequency[Quantity[7, \"kHz\"], Quantity[8, \"kHz\"]]], \"Seen\"]", "Quantity[1000, \"Hz\"]"), ("AliasFrequency[Quantity[0, \"Hz\"], Quantity[8, \"kHz\"]]", "refused above 0")]),
    Entry::run("AliasPlot[frequency: Frequency, rate: SamplingRate] -> Drawing", "a fast wave and the slow one that goes through the same samples", Machine, filter::alias_plot).cite(SHANNON).examples(&[("AliasPlot[Quantity[7, \"kHz\"], Quantity[8, \"kHz\"]]", "AliasPlot[Quantity[7, \"kHz\"], Quantity[8, \"kHz\"]]")]),
    Entry::run("Downsample[data: List, n: Integer] -> List", "every n-th value, beginning with the first", Exact, |cx, a| filter::thin(cx, a, false)).cite(OPPENHEIM).examples(&[("Downsample[{1, 2, 3, 4, 5}, 2]", "{1, 3, 5}"), ("Downsample[{1, 2}, 0]", "refused whole number from 1")]),
    Entry::run("Upsample[data: List, n: Integer] -> List", "the values with n - 1 zeros behind each", Exact, |cx, a| filter::thin(cx, a, true)).cite(OPPENHEIM).examples(&[("Upsample[{1, 2}, 3]", "{1, 0, 0, 2, 0, 0}"), ("Upsample[{1, 2}, 0]", "refused whole number from 1")]),
    // ---------- transforms of formulas ----------
    Entry::known("LaplaceTransform[f: Formula, t: Variable, s: Variable] -> Formula", "the integral of f e^(-s t) over t from 0 to infinity").cite(WL).examples(&[("LaplaceTransform[t Exp[-t], t, s]", "1/(s + 1)^2"), ("LaplaceTransform[Sin[2 t], t, s]", "2/(s^2 + 4)")]),
    Entry::known("InverseLaplaceTransform[f: Formula, s: Variable, t: Variable] -> Formula", "the function of t whose Laplace transform this is, for t above 0").cite(WL).examples(&[("InverseLaplaceTransform[1/(s^2 + 1), s, t]", "Sin[t]")]),
    Entry::known("FourierTransform[f: Formula, t: Variable, w: Variable] -> Formula", "the integral of f e^(i w t) over all t, divided by √(2π); other books have another sign or factor").cite(WL).examples(&[("FourierTransform[Exp[-t^2/2], t, w]", "Exp[-w^2/2]")]),
    Entry::known("InverseFourierTransform[f: Formula, w: Variable, t: Variable] -> Formula", "the function whose Fourier transform this is: the integral of f e^(-i w t), divided by √(2π)").cite(WL).examples(&[("InverseFourierTransform[Exp[-w^2/2], w, t]", "Exp[-t^2/2]")]),
    Entry::known("ZTransform[f: Formula, n: Variable, z: Variable] -> Formula", "the sum of f z^(-n) over n = 0, 1, 2, ...").cite(WL).examples(&[("ZTransform[2^n, n, z]", "z/(z - 2)")]),
    Entry::known("InverseZTransform[f: Formula, z: Variable, n: Variable] -> Formula", "the sequence whose z-transform this is").cite(WL).examples(&[("InverseZTransform[z/(z - 2), z, n]", "2^n")]),
    Entry::known("FourierSeries[f: Formula, range: List, n: Integer] -> Formula", "a function that repeats, as a sum of sines and cosines up to the n-th").examples(&[("FourierSeries[t, {t, -Pi, Pi}, 2]", "2 Sin[t] - Sin[2 t]")]),
    Entry::kind("WaveShape", "square wave, triangle wave or sawtooth wave", transforms::is_wave).read(transforms::wave).said(|e| format!("{} wave", e.as_str().unwrap_or(""))).samples(&[("square wave", "\"square\""), ("sawtooth", "\"sawtooth\"")]),
    Entry::run("WaveSeries[wave: WaveShape, terms: Integer = 5] -> Formula", "a square, triangle or sawtooth wave between -1 and 1 with the period 2π, as a sum of so many sines", Exact, transforms::waves).cite("the usual tables; compared with the integrals by SymPy 1.14")
        .cards(&[("Picture", "Plot[WaveSeries[wave, terms], {x, -2 Pi, 2 Pi}]")])
        .ask(&["[(what is|find)] [the] fourier series (of|for) (a|the) {wave}", "fourier series of (a|the) {wave} (with|up to) {terms} terms"])
        .examples(&[("WaveSeries[\"square\", 2]", "4 Sin[x]/Pi + 4 Sin[3 x]/(3 Pi)"), ("WaveSeries[\"triangle\", 2]", "8 Sin[x]/Pi^2 - 8 Sin[3 x]/(9 Pi^2)"), ("WaveSeries[\"sawtooth\", 2]", "2 Sin[x]/Pi - Sin[2 x]/Pi"), ("fourier series of a square wave", "WaveSeries[\"square\"]"), ("WaveSeries[\"square\", 0]", "refused from 1 to 100")]),
    Entry::run("TransformTable[name: Text = \"laplace\"] -> Any", "the usual pairs of a transform: laplace, fourier or z", Exact, transforms::table).cite(WL)
        .ask(&["[(show|give me|list|a)] [the] (table of laplace transforms|laplace transform table|laplace table|common laplace transforms|list of laplace transforms)"]).examples(&[("laplace transform table", "TransformTable[]"), ("TransformTable[\"radon\"]", "refused laplace, fourier or z")]),
    Entry::means("FourierTable[] -> Any", "the usual pairs of the Fourier transform", "TransformTable[\"fourier\"]").cite(WL).ask(&["[(show|give me|list|a)] [the] (table of fourier transforms|fourier transform table|fourier table|common fourier transforms|list of fourier transforms)"]).examples(&[("fourier transform table", "TransformTable[\"fourier\"]")]),
    Entry::means("ZTable[] -> Any", "the usual pairs of the z-transform", "TransformTable[\"z\"]").cite(WL).ask(&["[(show|give me|list|a)] [the] (table of z transforms|z transform table|z-transform table|table of z-transforms|common z transforms)"]).examples(&[("z transform table", "TransformTable[\"z\"]")]),
    // ---------- still to come ----------
    Entry::planned("EqualRippleFilter[type: FilterType, edges: List, rate: SamplingRate] -> LinearSystem", "a filter without feedback whose error is spread evenly (Parks and McClellan)"),
    Entry::planned("ContinuousWaveletTransform[data: Samples] -> Any", "how strong each frequency is at each moment, by stretched wavelets").ask(&[concat!("(continuous wavelet transform|cwt|morlet wavelet)", of!(), "{data}")]),
    Entry::planned("Convolve[f: Formula, g: Formula, x: Variable, y: Variable] -> Formula", "the convolution of two functions over all numbers"),
]);
