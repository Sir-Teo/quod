#!/usr/bin/env python3
"""Transcribe the CODATA 2022 tables from the text of arXiv:2409.03787 (CC BY 4.0).

  pdftotext -layout 2409.03787.pdf paper.txt
  python3 -I scripts/facts/build_constants.py paper.txt crates/quod-facts/data/constants.tsv

Tables XXXIII to XXXV are read line by line. Rows whose exponent lands on
another line in the text layer are written out by hand below.
"""
import re, sys

text = open(sys.argv[1], encoding="utf-8").read().replace("\f", "").split("\n")
start = next(i for i, l in enumerate(text) if l.startswith("TABLE XXXIII:"))
end = next(i for i, l in enumerate(text) if re.match(r"\s*TABLE XXXVI\W", l))
VALUE = re.compile(r"(?<![\w.])(−?\d[\d ]*(?:\.\d[\d ]*\d|\.\d)?)(\(\d+\)|(?: ?\. \. \.)|)(?: × 10(−?\d+))?(?=\s|$)")


def unit(u):
    u = u.replace("\u2126", "Ω")
    u = re.sub(r"[\[\]]|(?<=\])[a-g]$", "", re.sub(r"\][a-g]$", "]", u.strip()))
    u = {"Js": "J s", "s T": "s−1 T−1", "ms": "m s−1", "(GeV/c2 )−2": "GeV−2"}.get(u, u)
    up, down = [], []
    for t in u.replace("/", " /").split():
        if t.startswith("/"): up = up[:-1] + [up[-1] + t] if up else [t]; continue
        m = re.fullmatch(r"([A-Za-zΩ]+)(−?\d+)?", t)
        if not m: continue
        e = (m[2] or "1").replace("−", "-")
        (down if e[0] == "-" else up).append(m[1] + ("" if e.strip("-") == "1" else "^" + e.strip("-")))
    up, down = [[x.replace("Ω", "ohm") for x in y] for y in (up, down)]
    s = "*".join(up) or ("1" if down else "")
    return s + ("/" + (down[0] if len(down) == 1 else "(" + "*".join(down) + ")") if down else "")


rows, parent, last = [], "", ""
for l in text[start:end]:
    m = re.search(r"\s+(\d\.\d × 10\s?−\d+|exact)\s*$", l)
    if not m: continue
    body = l[:m.start()]
    v = [x for x in VALUE.finditer(body) if len(x[1]) >= 4 or x[2]]
    if not v: continue
    v = v[-1]
    val = v[1].replace(" ", "").replace("−", "-") + v[2].replace(" ", "") + ("e" + v[3].replace("−", "-") if v[3] else "")
    left, u = body[:v.start()], unit(body[v.end():])
    label = re.split(r"\s{2,}", left.strip())[0]
    label = label.replace("massd", "mass")   # a footnote mark
    name = re.match(r"[A-Za-z][A-Za-z \-]*[a-z]|", label)[0]
    name = re.sub(r" (N ?A )?(NA m\w?|m|h|eh|over)$", "", name)
    if not left.strip(): name = f"{last} in {u}"
    elif name == "energy equivalent": name = f"{parent} energy equivalent"; last = name
    elif label.startswith("to ") and not label.startswith("to alpha"): name = f"{parent} {name}"
    else: parent = last = name
    rows.append([name, "", val, u])

# value as printed -> name; other names; symbol. "-" drops the row.
FIX = {}
for line in """
299792458|speed of light in vacuum;speed of light;c
1.25663706127(20)e-6|vacuum magnetic permeability;permeability of free space|magnetic constant|vacuum permeability|mu0|mu_0;mu_0
0.99999999987(16)|-
8.8541878188(14)e-12|vacuum electric permittivity;permittivity of free space|electric constant|vacuum permittivity|epsilon0|epsilon_0;epsilon_0
376.730313412(59)|characteristic impedance of vacuum;impedance of free space|vacuum impedance;Z_0
6.67430(15)e-11|Newtonian constant of gravitation;gravitational constant|newton constant|newtons constant|newton's constant|universal gravitational constant|big g|constant of gravitation;G
6.70883(15)e-39|Newtonian constant of gravitation over h-bar c;;G/(hbar*c)
6.62607015e-34|Planck constant;plancks constant|planck's constant;h
4.135667696...e-15|Planck constant in eV/Hz;planck constant in ev s|planck constant in ev;h
1.054571817...e-34|reduced Planck constant;h bar|hbar|h-bar|dirac constant;hbar
6.582119569...e-16|reduced Planck constant in eV s;hbar in ev s;hbar
197.3269804...|reduced Planck constant times c;hbar c|hbar*c;hbar*c
2.176434(24)e-8|Planck mass;;m_P
1.220890(14)e19|Planck mass energy equivalent;planck energy;m_P*c^2
1.416784(16)e32|Planck temperature;;T_P
1.616255(18)e-35|Planck length;;l_P
5.391247(60)e-44|Planck time;;t_P
1.602176634e-19|elementary charge;electron charge magnitude|charge of an electron|charge of the electron|electron charge|charge of a proton|proton charge|electric charge of the electron;e
1.519267447...e15|elementary charge over h-bar;;e/hbar
2.067833848...e-15|magnetic flux quantum;flux quantum;Phi_0
7.748091729...e-5|conductance quantum;quantum of conductance;G_0
12906.40372...|inverse of conductance quantum;;1/G_0
483597.8484...e9|Josephson constant;;K_J
25812.80745...|von Klitzing constant;klitzing constant;R_K
9.2740100657(29)e-24|Bohr magneton;;mu_B
5.0507837393(16)e-27|nuclear magneton;;mu_N
1.39962449171(44)e10|Bohr magneton over h;;mu_B/h
46.686447719(15)|Bohr magneton over hc;;mu_B/(h*c)
0.67171381472(21)|Bohr magneton over k;;mu_B/k
7.6225932188(24)|nuclear magneton over h;;mu_N/h
2.54262341009(79)e-2|nuclear magneton over hc;;mu_N/(h*c)
3.6582677706(11)e-4|nuclear magneton over k;;mu_N/k
7.2973525643(11)e-3|fine-structure constant;fine structure constant|sommerfeld constant|alpha constant;alpha
1137.035999177(21)|=137.035999177(21)=inverse fine-structure constant;inverse fine structure constant;1/alpha
3.2898419602500(36)e15|Rydberg frequency;;c*R_inf
2.1798723611030(24)e-18|Rydberg energy;rydberg unit of energy;h*c*R_inf
13.605693122990(15)|Rydberg energy in eV;;h*c*R_inf
10973731.568157(12)|Rydberg constant;;R_inf
4.3597447222060(48)e-18|Hartree energy;hartree;E_h
27.211386245981(30)|Hartree energy in eV;hartree in ev;E_h
3.6369475467(11)e-4|quantum of circulation;;pi*hbar/m_e
31.1663787(6)e-5|=1.1663787(6)e-5=Fermi coupling constant;fermi constant;G_F
0.22305(23)|weak mixing angle;weinberg angle|sin^2 of the weak mixing angle;sin^2(theta_W)
8.1871057880(26)e-14|electron mass energy equivalent;electron rest energy;m_e*c^2
0.51099895069(16)|electron mass energy equivalent in MeV;electron mass in mev|electron rest energy in mev;m_e*c^2
9.1093837139(28)e-31|electron mass;mass of an electron|mass of the electron|electron rest mass;m_e
1.6726219259(5|-
3.8615926744(12)e-13|reduced Compton wavelength;;lambda_C
2.42631023538(76)e-12|Compton wavelength;electron compton wavelength;lambda_C
2.8179403205(13)e-15|classical electron radius;electron radius;r_e
6.6524587051(62)e-29|Thomson cross section;;sigma_e
1.15965218046(18)e-3|electron magnetic moment anomaly;electron anomalous magnetic moment;a_e
-2.00231930436092(36)|electron g-factor;electron g factor;g_e
-658.2275856(27)|electron to shielded proton magnetic moment ratio;;mu_e/mu_p'
864.05823986(70)|electron to bound helion magnetic moment ratio;;mu_e/mu_h
1.76085962784(55)e11|electron gyromagnetic ratio;;gamma_e
28024.9513861(87)|electron gyromagnetic ratio in MHz/T;;gamma_e
1.883531627(42)e-28|muon mass;mass of a muon;m_mu
1.16592062(41)e-3|muon magnetic moment anomaly;muon anomalous magnetic moment|muon g-2;a_mu
3.16754(21)e-27|tau mass;mass of a tau;m_tau
1.67262192595(52)e-27|proton mass;mass of a proton|mass of the proton;m_p
8.4075(64)e-16|proton rms charge radius;proton radius|radius of a proton|proton charge radius;r_p
1.4105705830(58)e-26|shielded proton magnetic moment;;mu_p'
1.5209931551(62)e-3|shielded proton magnetic moment to Bohr magneton ratio;;
2.792775648(11)|shielded proton magnetic moment to nuclear magneton ratio;;
2.56715(41)e-5|proton magnetic shielding correction;;sigma_p'
2.6752218708(11)e8|proton gyromagnetic ratio;;gamma_p
42.577478461(18)|proton gyromagnetic ratio in MHz/T;;gamma_p
2.675153194(11)e8|shielded proton gyromagnetic ratio;;gamma_p'
42.57638543(17)|shielded proton gyromagnetic ratio in MHz/T;;gamma_p'
1.67492750056(85)e-27|neutron mass;mass of a neutron|mass of the neutron;m_n
1.38844948(40)e-3|neutron-proton mass difference in u;;m_n-m_p
2.07214712(60)e-13|neutron-proton mass difference energy equivalent;;(m_n-m_p)*c^2
1.29333251(38)|neutron-proton mass difference energy equivalent in MeV;;(m_n-m_p)*c^2
-0.68499694(16)|neutron to shielded proton magnetic moment ratio;;mu_n/mu_p'
-2.1274977624(17)|bound helion magnetic moment to nuclear magneton ratio;;
-0.76176657721(66)|bound helion to proton magnetic moment ratio;;
-0.7617861334(31)|bound helion to shielded proton magnetic moment ratio;;
2.0378946078(18)e8|bound helion gyromagnetic ratio;;gamma_h
32.434100033(28)|bound helion gyromagnetic ratio in MHz/T;;gamma_h
6.6446573450(21)e-27|alpha particle mass;mass of an alpha particle;m_alpha
6.02214076e23|Avogadro constant;avogadro number|avogadros number|avogadro's number|avogadros constant|avogadro's constant;N_A
1.380649e-23|Boltzmann constant;boltzmanns constant|boltzmann's constant;k
8.617333262...e-5|Boltzmann constant in eV/K;boltzmann constant in ev;k
2.083661912...e10|Boltzmann constant in Hz/K;;k/h
69.50348004...|Boltzmann constant in inverse meter per kelvin;;k/(h*c)
1.66053906892(52)e-27|atomic mass constant;atomic mass unit|unified atomic mass unit|dalton|amu|mass of a dalton;m_u
1.49241808768(46)e-10|atomic mass constant energy equivalent;;m_u*c^2
931.49410372(29)|atomic mass constant energy equivalent in MeV;atomic mass unit in mev|amu in mev|dalton in mev;m_u*c^2
1.00000000105(31)e-3|molar mass constant;;M_u
3.990312712...e-10|molar Planck constant;;N_A*h
8.314462618...|molar gas constant;gas constant|ideal gas constant|universal gas constant|rydberg gas constant;R
96485.33212...|Faraday constant;faradays constant|faraday's constant;F
100000|standard-state pressure;standard pressure;p_0
101325|standard atmosphere;atmospheric pressure|standard atmospheric pressure;atm
22.71095464...e-3|molar volume of ideal gas (273.15 K, 100 kPa);molar volume at stp|molar volume of an ideal gas at stp|molar volume of an ideal gas;V_m
2.651645804...e25|Loschmidt constant (273.15 K, 100 kPa);loschmidt constant;n_0
22.41396954...e-3|molar volume of ideal gas (273.15 K, 101.325 kPa);molar volume at 1 atm;V_m
2.686780111...e25|Loschmidt constant (273.15 K, 101.325 kPa);;n_0
-1.15170753496(47)|Sackur-Tetrode constant (1 K, 100 kPa);sackur tetrode constant;S_0/R
-1.16487052149(47)|Sackur-Tetrode constant (1 K, 101.325 kPa);;S_0/R
5.670374419...e-8|Stefan-Boltzmann constant;stefan boltzmann constant|stefans constant|stefan's constant;sigma
1.191042972...e-16|first radiation constant for spectral radiance;;c_1L
3.741771852...e-16|first radiation constant;;c_1
1.438776877...e-2|second radiation constant;;c_2
2.897771955...e-3|Wien wavelength displacement law constant;wien displacement constant|wiens constant|wien's displacement constant|wien constant|wien displacement law constant;b
5.878925757...e10|Wien frequency displacement law constant;;b'
1.00207697(28)e-13|copper x unit;cu x unit;xu(CuKalpha_1)
1.00209952(53)e-13|molybdenum x unit;mo x unit;xu(MoKalpha_1)
1.00001495(90)e-10|angstrom star;;A*
5.431020511(89)e-10|lattice parameter of silicon;silicon lattice constant|lattice constant of silicon;a
1.920155716(32)e-10|lattice spacing of ideal Si (220);;d_220
1.205883199(60)e-5|molar volume of silicon;;V_m(Si)
2.73092453446(85)e-22|natural unit of momentum;;m_e*c
1.28808866644(40)e-21|natural unit of time;;hbar/(m_e*c^2)
8.2387235038(13)e-8|atomic unit of force;;E_h/a_0
6.6236182375082(72)e-3|atomic unit of current;;e*E_h/hbar
1.08120238677(51)e12|atomic unit of charge density;;e/a_0^3
9.7173624424(30)e21|atomic unit of electric field gradient;;E_h/(e*a_0^2)
1.64877727212(51)e-41|atomic unit of electric polarizability;;e^2*a_0^2/E_h
3.2063612996(15)e-53|atomic unit of 1st hyperpolarizability;;e^3*a_0^3/E_h^2
1.85480201315(58)e-23|atomic unit of magnetic dipole moment;;hbar*e/m_e
7.8910365794(49)e-29|atomic unit of magnetizability;;e^2*a_0^2/m_e
""".strip().split("\n"):
    k, v = line.split("|", 1)
    FIX[k] = v
HAND = """Bohr radius|radius of hydrogen atom in the bohr model|atomic unit of length;a_0;5.29177210544(82)e-11;m
quantum of circulation times two;h/m_e;7.2738950934(23)e-4;m^2/s
molar mass of carbon-12;M(12C);12.0000000126(37)e-3;kg/mol
atomic unit of time;hbar/E_h;2.4188843265864(26)e-17;s
atomic unit of velocity;alpha*c;2.18769126216(34)e6;m/s
atomic unit of momentum;hbar/a_0;1.99285191545(31)e-24;kg*m/s
atomic unit of electric field;E_h/(e*a_0);5.14220675112(80)e11;V/m
atomic unit of electric dipole moment;e*a_0;8.4783536198(13)e-30;C*m
atomic unit of electric quadrupole moment;e*a_0^2;4.4865515185(14)e-40;C*m^2
atomic unit of 2nd hyperpolarizability;e^4*a_0^4/E_h^3;6.2353799735(39)e-65;C^4*m^4/J^3
atomic unit of magnetic flux density;hbar/(e*a_0^2);2.35051757077(73)e5;T
atomic unit of permittivity;e^2/(a_0*E_h);1.11265005620(17)e-10;F/m""".split("\n")

out, seen = [], set()
for name, _, val, u in rows:
    alias = sym = ""
    if val in FIX:
        f = FIX[val]
        if f == "-": continue
        if f[0] == "=": _, val, f = f.split("=", 2)
        name, alias, sym = f.split(";")
        if val.startswith("1.1663787"): u = "1/GeV^2"
    if (val, u) in (("1.602176634e-19", "J"), ("27.211386245981(30)", "V")) or u == "MeV/c": continue  # repeats
    if val == "10" or not name or (val, u) in seen: continue
    if name.startswith(("molar mass of", "atomic unit")) and val not in FIX and "(" not in val: continue
    if re.search(r"\b[na]\.u\.", name) or name[0] in "na" and name.startswith(("n.u", "a.u", "n in", "a in")): continue
    seen.add((val, u))
    out.append([name + ("|" + alias if alias else ""), sym, val, u])
for h in HAND:
    a = h.split(";")
    out.append(a)
# Definitions that are not in those tables.
for h in """caesium hyperfine frequency|cesium hyperfine frequency|hyperfine transition frequency of cs-133|definition of the second;Delta nu_Cs;9192631770;Hz;si
luminous efficacy|luminous efficacy of 540 THz radiation;K_cd;683;lm/W;si
standard acceleration of gravity|standard gravity|acceleration due to gravity|acceleration of gravity|gravitational acceleration|gravity of earth standard|little g;g_n;9.80665;m/s^2;si
astronomical unit|astronomical unit of length;au;149597870700;m;iau
light-year|light year|lightyear;ly;9460730472580800;m;iau
parsec;pc;3.08567758149136...e16;m;iau""".split("\n"):
    out.append(h.split(";"))
names = [r[0].split("|")[0].lower() for r in out]
dup = {n for n in names if names.count(n) > 1}
if dup: print("duplicate names:", dup)
with open(sys.argv[2], "w", encoding="utf-8") as f:
    f.write("#name|other names\tsymbol\tvalue\tunit\tsource\n")
    for r in out: f.write("\t".join((r + ["codata"])[:5]) + "\n")
print(len(out), "constants")
unused = [k for k in FIX if not any(k == r[2] or FIX[k].startswith("=") for r in rows) and FIX[k] != "-"]
if unused: print("not found in the paper text:", unused)
