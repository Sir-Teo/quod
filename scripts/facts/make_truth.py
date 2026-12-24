"""Independent answers for the tests: python make_truth.py DATA_DIR TRUTH_DIR WB_JSON_DIR

Needs SymPy, which the crate itself never uses. Shares no code with the crate:
molar masses are added up with fractions, and balances come from SymPy null spaces
of every subset of the substances."""
import itertools, json, os, random, re, sys
from collections import Counter
from decimal import Decimal, getcontext
from fractions import Fraction as F
from sympy import Matrix, Rational, ilcm, igcd

getcontext().prec = 60
data, out, wb = sys.argv[1:4]
random.seed(20261223)


def rows(name):
    return [l.rstrip("\n").split("\t") for l in open(f"{data}/{name}", encoding="utf-8") if l[0] != "#"]


def count(formula):
    """Atoms and charge, by rewriting the formula as a sum Python can evaluate."""
    charge = 0
    if "^" in formula:
        formula, c = formula.split("^")
        charge = int((c[:-1] or "1")) * (1 if c[-1] == "+" else -1)
    total = Counter()
    for part in formula.split("·"):
        k, part = re.fullmatch(r"([\d.]*)(.*)", part).groups()
        stack = [Counter()]
        for sym, op, cl, n in re.findall(r"([A-Z][a-z]?)|([(\[])|([)\]])|(\d+(?:\.\d+)?)", part + ""):
            if sym:
                last = Counter({sym: F(1)})
            elif op:
                stack.append(Counter())
                continue
            elif cl:
                last = stack.pop()
            else:
                for s, v in last.items():
                    stack[-1][s] += v * (F(n) - 1)
                continue
            for s, v in last.items():
                stack[-1][s] += v
        for s, v in stack[0].items():
            total[s] += v * F(k or 1)
    return {s: v for s, v in total.items() if v}, charge


weights = {}
for r in rows("elements.tsv"):
    w, short = r[8], r[9]
    if not w:
        continue
    if w[0] == "[":
        lo, hi = (F(x) for x in w.strip("[]").split(","))
        weights[r[1]] = lo, F(re.split(r"\+-|\(", short)[0]), hi
    else:
        v, u = w.rstrip(")").split("(")
        ulp = F(1, 10 ** len(v.split(".")[1])) if "." in v else F(1)
        weights[r[1]] = F(v) - int(u) * ulp, F(v), F(v) + int(u) * ulp
ME = [F("5.485799090441e-4"), F("5.485799090441e-4") - F("0.000000000097e-4"), F("5.485799090441e-4") + F("0.000000000097e-4")]


def dec(x):
    d = Decimal(x.numerator) / Decimal(x.denominator)
    assert F(d) == x, x
    return format(d, "f")


with open(f"{out}/molar.tsv", "w", encoding="utf-8") as f:
    f.write("# formula, then lowest, conventional and highest sum of atomic weights less electrons (not yet times the molar mass constant)\n")
    extra = ["SO4^2-", "NH4^+", "Fe^3+", "[Fe(CN)6]^4-", "Cr2O7^2-", "Al2(SO4)3·18H2O", "CaSO4·0.5H2O", "YBa2Cu3O6.9", "Ca10(PO4)6(OH)2", "Pb(C2H5)4", "UO2(NO3)2·6H2O", "K4[Fe(CN)6]·3H2O"]
    for name in [r[1] for r in rows("../../../areas/solutions/src/substances.tsv")] + extra:
        atoms, q = count(name)
        if any(a not in weights for a in atoms):
            continue
        lo, mid, hi = (sum(n * weights[a][i] for a, n in atoms.items()) for i in range(3))
        if q > 0:
            lo, mid, hi = lo - q * ME[2], mid - q * ME[0], hi - q * ME[1]
        if q < 0:
            lo, mid, hi = lo - q * ME[1], mid - q * ME[0], hi - q * ME[2]
        f.write("\t".join([name, dec(lo), dec(mid), dec(hi)]) + "\n")


def rays(left, right):
    """All reactions that use as few substances as possible, by trying every subset."""
    fs = [(count(x), 1) for x in left] + [(count(x), -1) for x in right]
    kinds = sorted({a for (c, _), _ in fs for a in c})
    m = [[Rational(c.get(a, F(0)).numerator, c.get(a, F(0)).denominator) * s if a in c else 0 for (c, _), s in fs] for a in kinds]
    m.append([q * s for (_, q), s in fs])
    n, found = len(fs), []
    for k in range(1, n + 1):
        for sub in itertools.combinations(range(n), k):
            if any(set(r) <= set(sub) for r, _ in found):
                continue
            ns = Matrix([[row[i] for i in sub] for row in m]).nullspace()
            if len(ns) != 1:
                continue
            v = list(ns[0])
            if all(x > 0 for x in v) or all(x < 0 for x in v):
                l = ilcm(*[x.q for x in v])
                v = [abs(int(x * l)) for x in v]
                g = igcd(*v) if len(v) > 1 else v[0]
                w = [0] * n
                for i, x in zip(sub, v):
                    w[i] = x // g
                found.append((sub, w))
    return [w for _, w in found]


known = """C3H8 + O2 -> CO2 + H2O|KMnO4 + HCl -> KCl + MnCl2 + H2O + Cl2|Cu + HNO3 -> Cu(NO3)2 + NO + H2O|K4[Fe(CN)6] + H2SO4 + H2O -> K2SO4 + FeSO4 + (NH4)2SO4 + CO
MnO4^- + C2O4^2- + H^+ -> Mn^2+ + CO2 + H2O|Cr2O7^2- + Fe^2+ + H^+ -> Cr^3+ + Fe^3+ + H2O|H2O2 + KMnO4 + H2SO4 -> O2 + MnSO4 + K2SO4 + H2O|FeS2 + O2 -> Fe2O3 + SO2
NH3 + O2 -> NO + H2O|Ca3(PO4)2 + SiO2 + C -> CaSiO3 + CO + P4|P2I4 + P4 + H2O -> PH4I + H3PO4|C6H12O6 -> C2H5OH + CO2|Al2(SO4)3·18H2O -> Al2(SO4)3 + H2O|CaSO4·2H2O -> CaSO4·0.5H2O + H2O
HClO3 -> HClO4 + Cl2 + O2 + H2O|C + O2 -> CO + CO2|NaClO3 + HCl -> NaCl + ClO2 + Cl2 + H2O|Pb(N3)2 + Cr(MnO4)2 -> Cr2O3 + MnO2 + Pb3O4 + NO|H2 + O2 -> H2O + H2O2
[Cr(N2H4CO)6]4[Cr(CN)6]3 + KMnO4 + H2SO4 -> K2Cr2O7 + MnSO4 + CO2 + KNO3 + K2SO4 + H2O|CH4 + O2 -> CO2 + CO + H2O + C|S^2- + I2 -> I^- + S|H2O -> H2O2|KClO3 -> KCl + KClO4 + O2"""
eqs = [tuple([t.strip() for t in re.split(r" \+ ", side)] for side in e.split("->")) for e in re.split(r"[|\n]", known)]
pool = [r[1] for r in rows("../../../areas/solutions/src/substances.tsv")]
groups = [set("CHO"), set("CHON"), {"H", "O", "S", "Na"}, {"K", "Mn", "O", "H", "Cl"}, {"N", "H", "O"}, {"Fe", "O", "S", "H"}, {"Na", "Cl", "H", "O", "C"}, {"C", "O", "Ca", "H", "Cl"}]


def solve(l, r):
    rs = rays(l, r)
    return rs if rs and all(any(w[i] for w in rs) for i in range(len(l) + len(r))) else []


eqs = [(l, r, solve(l, r)) for l, r in eqs]
quota = {True: 80, False: 20}
while any(quota.values()):
    g = random.choice(groups)
    ok = sorted({p for p in pool if set(count(p)[0]) <= g})
    pick = random.sample(ok, min(len(ok), random.randint(3, 7)))
    k = random.randint(1, len(pick) - 1)
    if len({json.dumps(sorted((a, str(n)) for a, n in count(p)[0].items())) for p in pick}) == len(pick):
        l, r = ({a for p in side for a in count(p)[0]} for side in (pick[:k], pick[k:]))
        if l != r and quota[False] == 0:
            continue
        rs = solve(pick[:k], pick[k:])
        if quota[bool(rs)]:
            quota[bool(rs)] -= 1
            eqs.append((pick[:k], pick[k:], rs))
with open(f"{out}/equations.tsv", "w", encoding="utf-8") as f:
    f.write("# equation, then every smallest reaction as coefficients; '-' if some substance can't take part\n")
    for l, r, rs in eqs:
        f.write(" + ".join(l) + " -> " + " + ".join(r) + "\t" + (" ".join(sorted(",".join(map(str, w)) for w in rs)) if rs else "-") + "\n")

names = {r[0]: r[2] for r in rows("countries.tsv")}
with open(f"{out}/worldbank.tsv", "w", encoding="utf-8") as f:
    f.write("# question, year, the World Bank's own unrounded figure\n")
    for code, q in [("SP.POP.TOTL", "population of"), ("NY.GDP.MKTP.CD", "gdp of"), ("NY.GDP.PCAP.CD", "gdp per capita of"), ("SP.DYN.LE00.IN", "life expectancy in"), ("SP.DYN.TFRT.IN", "fertility rate of"),
                    ("SP.URB.TOTL.IN.ZS", "urban population of"), ("SL.UEM.TOTL.ZS", "unemployment rate of"), ("FP.CPI.TOTL.ZG", "inflation in"), ("IT.NET.USER.ZS", "internet users in")]:
        rows_ = [r for r in json.load(open(f"{wb}/wb_{code}.json"))[1] if r["value"] is not None and r["country"]["id"] in names]
        last = {}
        for r in rows_:
            last[r["country"]["id"]] = max(last.get(r["country"]["id"], 0), int(r["date"]))
        for r in random.sample([r for r in rows_ if int(r["date"]) == last[r["country"]["id"]]], 12):
            f.write(f"{q} {names[r['country']['id']]}\t{r['date']}\t{r['value']!r}\n")
        for r in random.sample([r for r in rows_ if int(r["date"]) >= 1960], 20):
            f.write(f"{q} {names[r['country']['id']]} in {r['date']}\t{r['date']}\t{r['value']!r}\n")
