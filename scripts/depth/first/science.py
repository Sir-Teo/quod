"""Units, measurements with errors, physics, substances, control and circuits."""
import math
import sympy as sp
from make import *

r3 = lambda v, n=4: mp.nstr(mp.mpf(v), n)
topic('units')
says('km per mile', '1.609 km || 1.609', 'law')
says('miles per km', '0.6214 mi || 0.6214 || 0.62137', 'law')
says('seconds per day', '86400', 'law')
says('ounces per pound', '16', 'law')
says('convert 72 km/h to m/s', '20 m/s')
says('100 psi in bar', '6.895 bar', 'law')
says('8 l/100km in mpg us', r3(100/8*3.785411784/1.609344), 'python')
says('45 mpg uk in l/100km', r3(4.54609*100/(45*1.609344)), 'python')
says('-40 F in C', '-40')
says('UnitConvert[Quantity[70, "Miles"/"Hours"], "Meters"/"Seconds"]', r3(70*.44704, 6) + ' || 19558/625', 'python')
says('UnitConvert[Quantity[100, "DegreesFahrenheit"], "DegreesCelsius"]', '37.78 || 340/9', 'law')
says('UnitConvert[Quantity[2, "Hours"]]', '7200')
says('Quantity[5, "Feet"] + Quantity[7, "Inches"]', '67 & in || 5.583 & ft || 67/12 & ft || 67/12 & feet')
says('Quantity[6, "Newtons"]*Quantity[2, "Meters"]', '12 J || 12 N m || 12 N*m', 'law')
says('UnitSimplify[Quantity[20, "Watts"]*Quantity[3, "Seconds"]]', '60 J || 60 joules', 'law')
says('simplify kg m/s^2', 'newton || N', 'law')
says('what unit is kg/(m s^2)', 'pascal || Pa', 'law')
says('Sqrt[Quantity[49, "Meters"^2]]', '7 m || 7 meters')
says('UnitDimensions[Quantity[1, "Joules"]]', 'length & 2 & mass & time & -2', 'law')
says('CompatibleUnitQ[Quantity[1, "Pounds"], Quantity[1, "Grams"]]', 'true || yes', 'law')
says('UnitConvert[Quantity[5000, "Seconds"], MixedUnit[{"Hours", "Minutes", "Seconds"}]]', '1 h 23 min 20 s || 1 hours & 23 minutes & 20 seconds')
says('1.75 m in feet and inches', '5 ft & 8.9')
says('how many pints are in 3 uk gallons', '24', 'law')
says('is 5 kg more than 10 lb', 'yes', 'law')
topic('measurements with errors')
says('Around[4.0, 0.3]*Around[2.5, 0.1]', '10.0 & 0.85', 'python'); assert abs(10*math.hypot(.075, .04) - .85) < 1e-9
says('d = Around[7.0, 0.2]; d - d', '0 || 0.0')
says('Around[8.0, 0.6] + Around[3.0, 0.8]', '11.0 & 1.0')
V = [4.9, 5.1, 5.3, 4.7]
says('Around[{4.9, 5.1, 5.3, 4.7}]', '5.00 & 0.13', 'python'); assert abs(math.sqrt(sum((v - 5)**2 for v in V)/3/4) - .129) < 1e-3
says('(20.0 ± 0.5) / (4.0 ± 0.1)', '5.00 & 0.18 || 5.0 & 0.18', 'python'); assert abs(5*math.hypot(.025, .025) - .1768) < 1e-4
topic('motion and forces')
says('kinetic energy of 1500 kg at 20 m/s', '300000 J || 300 kJ')
says('how long does a stone fall from 30 m', r3(math.sqrt(60/9.80665), 3) + ' s', 'python')
says('range of a throw at 25 m/s and 40 degrees', '~62.8 m', 'python'); assert abs(625*math.sin(math.radians(80))/9.80665 - 62.76) < .02
says('period of a pendulum of 1.5 m', '2.457 s', 'python'); assert abs(2*math.pi*math.sqrt(1.5/9.80665) - 2.457) < 1e-3
says('force to accelerate 800 kg from 0 to 72 km/h in 10 s', '1600 N')
says('FormulaData["KineticEnergy"]', 'm v^2/2 || 1/2 m v^2 || (m v^2)/2', 'law')
says('formula for the orbital speed', 'sqrt || G M/r', 'law')
says('pressure at 35 m under water', '~3.5 bar || ~4.5 bar', 'law')
says('euler buckling load of a steel column 4 m long, pinned at both ends, E = 210 GPa, I = 800 cm^4', r3(math.pi**2*210e9*8e-6/16/1000, 4) + ' kN', 'python')
says('roof pitch 30 degrees, half span 5 m, length of the rafter', '5.774 m')
topic('heat, light and small things')
says('density of water at 60 C', '~983', 'source')
says('ideal gas: 2 mol at 300 K in 50 l, pressure', r3(2*8.314462618*300/.05/1000, 4) + ' kPa || 99774 || 0.9977 bar || 99.77', 'python')
says('wavelength of light with 6e14 Hz', '499.7 nm || 4.997', 'law')
says('energy of a photon of 500 nm in eV', '2.48 eV', 'python'); assert abs(1239.841984/500 - 2.4797) < 1e-4
says('peak wavelength of a black body at 4000 K', '724.4 nm', 'python'); assert abs(2897771.955/4000 - 724.443) < 1e-3
says('half life of caesium-137', '~30.1', 'source')
says('how much of 80 mg of iodine-131 is left after 24 days', '~10 mg', 'source')
says('critical angle from glass 1.5 to air', '41.81', 'python'); assert abs(math.degrees(math.asin(1/1.5)) - 41.81) < .01
says('time dilation at 0.8 c', '1.667 || 5/3', 'law')
topic('substances')
says('molar mass of Ca(OH)2', '74.09', 'source')
says('balance C3H8 + O2 -> CO2 + H2O', 'C3H8 + 5 O2 & 3 CO2 + 4 H2O')
says('balance MnO4- + Fe2+ + H+ -> Mn2+ + Fe3+ + H2O', 'MnO4^- + 5 Fe^2+ + 8 H^+ -> Mn^2+ + 5 Fe^3+ + 4 H2O')
refuse('balance Na + Cl2 -> KCl', 'law')
says('Molecule["caffeine"]', 'C8H10N4O2', 'source')
says('molar mass of ethanol', '46.07', 'source')
drawn('draw aspirin')
drawn('structure of glucose')
says('boiling point of acetone', '~56 °C || ~329 K', 'source')
says('melting point of naphthalene', '~80 °C || ~353 K', 'source')
says('ph of 0.01 M HCl', '2.0 || 2', 'law')
says('ph of a buffer of 0.1 M acetic acid and 0.2 M acetate with pKa 4.76', '5.06', 'python'); assert abs(4.76 + math.log10(2) - 5.061) < 1e-3
says('how many grams of NaCl for 500 ml of a 0.2 M solution', '5.844 || 5.84', 'source')
says('oxidation state of Cr in K2Cr2O7', '6', 'law')
says('elements that are liquid at room temperature', 'bromine & mercury', 'source')
says('ElementData["Copper", "AtomicNumber"]', '29', 'source')
says('ElementData["Copper", "MeltingPoint"]', '~1084.6 || ~1357.8', 'source')
says('electron configuration of iron', '3d6 || 3d^6', 'source')
says('translate dna ATGGCTTGGTAA', 'MAW || Met-Ala-Trp', 'python')
says('reverse complement of GATTACA', 'TGTAATC', 'python'); assert 'GATTACA'[::-1].translate(str.maketrans('ACGT', 'TGCA')) == 'TGTAATC'
topic('circuits')
says('voltage divider 9 V, 2k and 1k, output', '3 V')
says('current through 220 ohm at 5 V', '22.73 mA || 0.02273 A')
says('2 ohm in series with 6 ohm parallel to 3 ohm, total', '4')
says('time constant of 10 kohm and 47 uF', '0.47 s || 470 ms')
says('resonance frequency of 10 mH and 100 nF', '5033 || 5.033 kHz', 'python'); assert abs(1/(2*math.pi*math.sqrt(1e-9)) - 5033) < 1
says('colour code of a 4.7 kohm resistor', 'yellow & violet & red', 'law')
says('impedance of 100 ohm and 0.2 H at 50 Hz', '118.1', 'python'); assert abs(math.hypot(100, 2*math.pi*10) - 118.1) < .01
topic('control and signals')
drawn('is s^2 + 4 s + 13 stable')
says('is s^3 + s^2 + 2 s + 8 stable', 'no || unstable || not stable', 'law')
says('step response of 9/(s^2 + 3 s + 9), overshoot', '16.3', 'python'); assert abs(100*math.exp(-math.pi*.5/math.sqrt(.75)) - 16.30) < .01
says('gain margin of 4/(s (s + 1) (s + 2))', '1.5 || 3.522', 'law'); assert abs(20*math.log10(1.5) - 3.522) < 1e-3
close('LQRegulatorGains[StateSpaceModel[{{{0, 1}, {0, 0}}, {{0}, {1}}}], {{{1, 0}, {0, 0}}, {{1}}}]', [[1, mp.sqrt(2)]], 'law')
t('ControllableModelQ[StateSpaceModel[{{{1, 0}, {0, 2}}, {{1}, {1}}}]]', 'value True', 'law')
says('OutputResponse[TransferFunctionModel[1/(s + 2), s], UnitStep[t], t]', '1/2 & E^(-2 t) || (1 - E^(-2 t))/2', 'law')
says('butterworth filter of order 2', 's^2 & 1.414 || sqrt(2) s', 'law')
says('FindPeaks[{0, 3, 1, 6, 2}]', '{2, 3} & {4, 6}')
exact('Abs[Fourier[{1, 0, -1, 0}, FourierParameters -> {1, -1}]]', [0, 2, 0, 2], 'hand')
drawn('BodePlot[10/(s^2 + 2 s + 10)]')
drawn('NyquistPlot[3/(s^3 + 3 s^2 + 3 s + 1)]')
