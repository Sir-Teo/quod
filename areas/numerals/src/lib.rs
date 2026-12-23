//! How numbers are written: digits, bases, words, rounding, memory of computers. And whole numbers: remainders, partitions.
//!
//! Typical questions: 2024 in roman numerals | 255 in hexadecimal | how do you write 1,234,567 in words | 3.14159 to 3
//! places | best fraction for pi below 1000
//! Truth: Python `format`, `int(x, base)`, `struct`, `fractions`, `decimal` for every rounding rule; SymPy for number
//! theory
//! Traps: "round" has at least five rules, the page names the one used; long and short scale of "billion"; digits of an
//! inexact number end where its precision ends
//! Later: Cunningham chains, sieves over ranges, proofs of primality for thousands of digits; lattices and curves are in
//! `numberfields`
#![forbid(unsafe_code)]
use quod_area::{Area, Entry};

pub const AREA: Area = Area::new("numerals", "Numbers and how they are written", &[
    // ---------- digits and places ----------
    Entry::planned("RealDigits[x: Number, base: Integer = 10] -> List", "the digits of a number and where the point stands"),
    Entry::planned("IntegerLength[n: Integer, base: Integer = 10] -> Integer", "how many digits a whole number has").ask(&["(how many digits are in|how many digits does|number of digits (of|in)) {n} have"]),
    Entry::planned("IntegerReverse[n: Integer] -> Integer", "with its digits in reverse order").ask(&["reverse the digits of {n}", "{n} with (its|the) digits reversed"]),
    Entry::planned("IntegerExponent[n: Integer, base: Integer = 10] -> Integer", "how often a number can be divided by another").ask(&["how often does {base} divide {n}", "how many (times|) zeros are at the end of {n}"]),
    Entry::planned("DigitCount[n: Integer] -> List", "how often each digit occurs").ask(&["how often does each digit occur in {n}"]),
    Entry::planned("DigitSum[n: Integer] -> Integer", "all digits added").ask(&["(digit sum|sum of the digits|sum of digits) of {n}"]),
    Entry::planned("DigitalRoot[n: Integer] -> Integer", "the digits added until one digit is left").ask(&["digital root of {n}"]),
    Entry::planned("NumberDigit[x: Number, place: Integer] -> Integer", "the digit at a place"),
    Entry::planned("NumberExpand[x: Number] -> List", "the value of each digit").ask(&["{x} in expanded form", "expanded form of {x}", "place values of {x}"]),
    Entry::planned("NumberDecompose[x: Any, units: List] -> List", "in as few pieces as possible, such as coins").ask(&["{x} in (coins|pieces) of {units}"]),
    Entry::planned("MixedFractionParts[x: Number] -> List", "the whole part and the fraction").ask(&["{x} as a mixed (number|fraction)"]),
    Entry::planned("NearestFraction[x: Number, largest: Integer] -> Number", "the best fraction whose denominator is not above a limit").ask(&["best fraction (for|of) {x} (below|with denominator up to|with denominators below) {largest}"]),
    Entry::planned("ContinuedFraction[x: Number, n: Integer = 10] -> List", "the terms of a continued fraction").ask(&["continued fraction (of|for) {x}"]),
    Entry::planned("FromContinuedFraction[terms: List] -> Number", "the number with these terms").ask(&["number with the continued fraction {terms}"]),
    Entry::planned("Convergents[x: Number, n: Integer = 10] -> List", "fractions that come nearer and nearer").ask(&["(convergents|good fractions) (of|for) {x}"]),
    // ---------- bases and signs ----------
    Entry::planned("BaseForm[n: Integer, base: Integer] -> Text", "a whole number in another base").ask(&["{n} in base {base}", "{n} to base {base}", "convert {n} to base {base}"]),
    Entry::planned("BinaryForm[n: Integer] -> Text", "with the digits 0 and 1").ask(&["{n} (in|to) binary", "binary (form|) of {n}"]),
    Entry::planned("OctalForm[n: Integer] -> Text", "with the digits 0 to 7").ask(&["{n} (in|to) octal"]),
    Entry::planned("HexadecimalForm[n: Integer] -> Text", "with the digits 0 to 9 and a to f").ask(&["{n} (in|to) (hexadecimal|hex)"]),
    Entry::planned("FromBase[digits: Text, base: Integer] -> Integer", "the number that these digits stand for in a base").ask(&["{digits} from base {base} [to decimal]"]),
    Entry::planned("NumeralOf[n: Integer, system: Words] -> Text", "in the signs of another people: Greek, Egyptian, Maya, Chinese").ask(&["{n} in {system} numerals"]),
    Entry::planned("OrdinalName[n: Integer] -> Text", "first, second, third").ask(&["{n} as an ordinal"]),
    // ---------- rounding; the name of the rule is always shown ----------
    Entry::planned("RoundTo[x: Number, places: Integer, Rule -> Text = \"HalfUp\"] -> Number", "to so many places after the point").ask(&["round {x} to {places} (decimal places|places|decimals)", "{x} to {places} (decimal places|places|decimals)"]),
    Entry::planned("RoundSignificant[x: Number, digits: Integer, Rule -> Text = \"HalfUp\"] -> Number", "to so many digits that count").ask(&["round {x} to {digits} significant (figures|digits)", "{x} to {digits} significant (figures|digits)"]),
    Entry::planned("SignificantDigits[x: Text] -> Integer", "how many digits of a number as it was typed count").ask(&["how many significant (figures|digits) (are in|has|does) {x} [have]"]),
    Entry::planned("ScientificNotation[x: Number] -> Text", "one digit before the point, and a power of ten").ask(&["{x} in (scientific notation|standard form)"]),
    Entry::planned("EngineeringNotation[x: Number] -> Text", "with powers of a thousand").ask(&["{x} in engineering notation"]),
    Entry::planned("MantissaExponent[x: Number, base: Integer = 10] -> List", "the digits and the power"),
    // ---------- how exact a number is ----------
    Entry::planned("Precision[x: Any] -> Number", "how many digits can be relied on").ask(&["precision of {x}"]),
    Entry::planned("Accuracy[x: Any] -> Number", "how many digits after the point can be relied on"),
    Entry::planned("SetPrecision[x: Any, digits: Number] -> Any", "with another number of digits"),
    Entry::planned("SetAccuracy[x: Any, digits: Number] -> Any", "with another number of digits after the point"),
    Entry::planned("Chop[x: Any, below: Number = 1/10000000000] -> Any", "with numbers near 0 made 0"),
    Entry::planned("Threshold[x: Any, rule: Any] -> Any", "with small entries made 0, by several rules"),
    Entry::planned("Unitize[x: Any] -> Any", "0 where it is 0, and 1 elsewhere"),
    Entry::planned("InexactNumberQ[x: Any] -> Truth", "is it a rounded number?"),
    Entry::planned("MachineNumberQ[x: Any] -> Truth", "is it a number of the size that the processor has?"),
    Entry::planned("PossibleZeroQ[x: Any] -> Truth", "is it 0, as far as can be seen from decimals?"),
    Entry::planned("NonNegative[x: Number] -> Truth", "is it 0 or above?"),
    Entry::planned("NonPositive[x: Number] -> Truth", "is it 0 or below?"),
    Entry::planned("IntervalMemberQ[range: Any, x: Any] -> Truth", "does a number lie in an interval?"),
    Entry::planned("DirectedInfinity[z: Any] -> Any", "without bound in one direction"),
    // ---------- in the memory of a computer ----------
    Entry::planned("BitAnd[a: Integer, b: Integer] -> Integer", "1 where both have a 1").ask(&["bitwise and of {a} and {b}"]),
    Entry::planned("BitOr[a: Integer, b: Integer] -> Integer", "1 where one of them has a 1").ask(&["bitwise or of {a} and {b}"]),
    Entry::planned("BitXor[a: Integer, b: Integer] -> Integer", "1 where exactly one has a 1").ask(&["(bitwise|) xor of {a} and {b}"]),
    Entry::planned("BitNot[a: Integer] -> Integer", "0 and 1 exchanged: -1 - a"),
    Entry::planned("BitShiftLeft[a: Integer, by: Integer = 1] -> Integer", "moved to the left").ask(&["shift {a} left by {by}"]),
    Entry::planned("BitShiftRight[a: Integer, by: Integer = 1] -> Integer", "moved to the right").ask(&["shift {a} right by {by}"]),
    Entry::planned("BitLength[a: Integer] -> Integer", "how many binary digits are needed").ask(&["how many bits (are needed|does it take|do I need) (for|to store) {a}"]),
    Entry::planned("TwosComplement[n: Integer, bits: Integer] -> Text", "how a computer stores a number below 0").ask(&["{n} in {bits} bit two's complement", "two's complement of {n} in {bits} bits"]),
    Entry::planned("FloatingPointForm[x: Number, bits: Integer = 64] -> Any", "sign, exponent and fraction of the nearest number of the processor").ask(&["{x} as a {bits} bit (float|floating point number)"]),
    Entry::planned("FloatingPointError[x: Number, bits: Integer = 64] -> Number", "how far the nearest number of the processor is off"),
    // ---------- chance; the seed is shown with the answer ----------
    Entry::planned("RandomReal[range: Any = 1] -> Number", "a number at random between two bounds").ask(&["random number between 0 and 1"]),
    Entry::planned("RandomInteger[range: Any = 1] -> Integer", "a whole number at random"),
    Entry::planned("RandomComplex[range: Any = 1] -> Any", "a complex number at random"),
    Entry::planned("RandomPrime[range: Any] -> Integer", "a prime at random"),
    Entry::planned("SeedRandom[seed: Integer] -> Any", "makes the numbers that follow the same each time"),
    Entry::planned("BlockRandom[e: Held] -> Any", "works something out without using up random numbers"),
    // ---------- whole numbers ----------
    Entry::planned("CompositeQ[n: Integer] -> Truth", "can it be divided?").ask(&["is {n} (composite|a composite number)"]),
    Entry::planned("CoprimeQ[a: Integer, b: Integer] -> Truth", "do they share no divisor above 1?").ask(&["are {a} and {b} (coprime|relatively prime)"]),
    Entry::planned("SquareFreeQ[n: Integer] -> Truth", "is it divisible by no square above 1?").ask(&["is {n} square-free"]),
    Entry::planned("QuotientRemainder[a: Integer, b: Integer] -> List", "how often it goes, and what is left").ask(&["{a} divided by {b} with remainder", "quotient and remainder of {a} (and|by) {b}"]),
    Entry::planned("ExtendedGCD[a: Integer, b: Integer] -> List", "the greatest common divisor and how it is made of the two").ask(&["(extended euclidean algorithm|extended gcd) (for|of) {a} and {b}"]),
    Entry::planned("ModularInverse[a: Integer, n: Integer] -> Integer", "the number that gives 1 with it, modulo n").ask(&["(modular inverse|inverse) of {a} (mod|modulo) {n}"]),
    Entry::planned("ChineseRemainder[remainders: List, moduli: List] -> Integer", "the smallest number with these remainders").ask(&["number with remainders {remainders} (mod|modulo|for) {moduli}"]),
    Entry::planned("MultiplicativeOrder[a: Integer, n: Integer] -> Integer", "the smallest power that gives 1, modulo n").ask(&["(multiplicative order|order) of {a} (mod|modulo) {n}"]),
    Entry::planned("PrimitiveRoot[n: Integer] -> Integer", "a number whose powers give all residues without a common divisor").ask(&["primitive root (of|modulo|mod) {n}"]),
    Entry::planned("JacobiSymbol[a: Integer, n: Integer] -> Integer", "1, -1 or 0; for a prime n it says whether a is a square").ask(&["(jacobi|legendre) symbol of {a} (over|and) {n}"]),
    Entry::planned("DivisorSum[n: Integer, f: Any] -> Any", "a function added up over all divisors"),
    Entry::planned("PerfectNumber[n: Integer] -> Integer", "the n-th number that is the sum of its other divisors").ask(&["(perfect number|perfect numbers) number {n}"]),
    Entry::planned("PerfectNumberQ[n: Integer] -> Truth", "is it the sum of its other divisors?").ask(&["is {n} (perfect|a perfect number)"]),
    Entry::planned("PolygonalNumber[sides: Integer, n: Integer] -> Integer", "the number of points in a triangle, square, pentagon and so on"),
    Entry::planned("PartitionsP[n: Integer] -> Integer", "in how many ways a number is a sum, whatever the order").ask(&["(number of partitions|how many partitions) of {n}"]),
    Entry::planned("IntegerPartitions[n: Integer] -> List", "all these ways").ask(&["(all|) partitions of {n}"]),
    Entry::planned("BellB[n: Integer] -> Integer", "in how many ways n things can be put into groups").ask(&["bell number {n}"]),
    Entry::planned("BernoulliB[n: Integer] -> Number", "a Bernoulli number").ask(&["bernoulli number {n}"]),
    Entry::planned("StirlingS1[n: Integer, k: Integer] -> Integer", "with sign, how many orders of n things have k cycles"),
    Entry::planned("StirlingS2[n: Integer, k: Integer] -> Integer", "in how many ways n things make k groups"),
    Entry::planned("PythagoreanTriples[largest: Integer] -> List", "whole sides of right triangles").ask(&["pythagorean triples (up to|below) {largest}"]),
    Entry::planned("SequenceRule[terms: List] -> Any", "rules that fit the first terms of a sequence; no finite list fixes one").ask(&["(next number|next term|rule) (in|of|for) {terms}"]),
    // ---------- numbers of the processor, and options ----------
    Entry::planned("Undefined -> Any", "no value at all"),
    Entry::planned("$MachinePrecision -> Number", "how many digits the numbers of the processor have"),
    Entry::planned("$MachineEpsilon -> Number", "the distance from 1 to the next number of the processor"),
    Entry::planned("$MaxMachineNumber -> Number", "the largest number of the processor"),
    Entry::planned("$MinMachineNumber -> Number", "the smallest number of the processor that has all its digits"),
    Entry::planned("$MaxExtraPrecision -> Number", "how many more digits may be used on the way"),
    Entry::planned("MachinePrecision -> Any", "option: with the numbers of the processor"),
    Entry::planned("WorkingPrecision -> Any", "option: how many digits are used on the way"),
    Entry::planned("PrecisionGoal -> Any", "option: how many digits are wanted"),
    Entry::planned("AccuracyGoal -> Any", "option: how many digits after the point are wanted"),
    Entry::planned("RandomSeeding -> Any", "option: where random numbers start"),
]);
