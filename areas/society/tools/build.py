"""Makes names.txt and figures.txt: python3 -I build.py DIR ../../../crates/quod-facts/data/countries.tsv ../src
In DIR are WDICSV.csv and WDISeries.csv from https://databank.worldbank.org/data/download/WDI_CSV.zip (CC BY 4.0). The licence
of every series is looked at: SIPRI, behind the figures of armed forces, does not allow commercial use.
names.txt is small, for the reader: the countries, code|name, other names|continent, and the head of every series after a #.
figures.txt is opened for an answer: after a line # for each series, in the same order, lines
code first_year v,v,,v with nothing where the World Bank has nothing."""
import csv, os, re, sys
here = os.path.dirname(os.path.abspath(__file__))
raw, countries, out = sys.argv[1:]
codes, lines, three = {}, [], {"WLD": "1W", "EUU": "EU"}
for l in open(countries, encoding="utf-8"):
    if l.startswith("#"): continue
    c = l.rstrip("\n").split("\t")
    if c[0] in ("1W", "EU"): continue  # below, without a continent
    names = [c[2]] + [a for a in c[3].split("|") if a and a.lower() != c[2].lower()]
    codes[c[0]], three[c[1]] = len(lines), c[0]
    lines.append(f"{c[0]}|{','.join(names)}|{c[4]}")
# Two sums of the World Bank are places too, but no country competes with them
codes["1W"], codes["EU"] = len(lines), len(lines) + 1
lines += ["1W|World,the world,whole world,worldwide,earth population,globe|", "EU|European Union,the eu,eu,e.u.|"]
def short(x, places):
    if places: x = round(x, places)
    elif abs(x) >= 1e5: x = float(f"{x:.4g}")
    t = f"{x:.{places}f}"
    return re.sub(r"\.?0+$", "", t) if places else re.sub(r"(0{3,})$", lambda m: f"e{len(m[1])}", t)
csv.field_size_limit(10**8)
about = {r["Series Code"]: r for r in csv.DictReader(open(f"{raw}/WDISeries.csv", encoding="utf-8-sig"))}
series = [l.rstrip("\n").split("|") for l in open(os.path.join(here, "series.txt"), encoding="utf-8") if not l.startswith("#")]
found = {s[1]: {} for s in series}
for r in csv.DictReader(open(f"{raw}/WDICSV.csv", encoding="utf-8-sig")):
    c = three.get(r["Country Code"])
    if r["Indicator Code"] in found and c:
        if d := {y: float(r[str(y)]) for y in range(2000, 2026) if r[str(y)]}: found[r["Indicator Code"]][c] = d
used, report, figures = set(), [], []
for key, code, name, unit, places, keep, words, what in series:
    meta = about[code]
    assert meta["License Type"] == "CC BY-4.0" and "commercial purposes" not in " ".join(meta.values()), code
    source = re.split(r", uri|, note|, publisher|;|, type", meta["Source"])[0].strip().rstrip(".,")
    places, _, size = places.partition(":")
    data = {c: {y: v / float(size or 1) for y, v in d.items()} for c, d in found[code].items()}
    body, newest = [], max(max(d) for d in data.values())
    for c in sorted(data, key=lambda c: codes[c]):
        d = data[c]; last = max(d)
        first = min(d) if keep == "y" else last
        body.append(f"{c} {first} " + ",".join(short(d[y], int(places)) if y in d else "" for y in range(first, last + 1)))
        used.add(c)
    lines.append(f"#{key}|{code}|{name}|{unit}|{words}|{what}|{source}")
    figures += ["#"] + body
    report.append((code, len(data), newest, sum(len(b) + 1 for b in body), source[:60]))
for name, text in (("names", lines), ("figures", figures)):
    with open(f"{out}/{name}.txt", "w", encoding="utf-8") as f: f.write("\n".join(text) + "\n")
for r in report: print(*r, sep=" | ")
print("countries without any figure:", [c for c in codes if c not in used])
print(len(report), "series,", sum(len(b) + 1 for b in figures), "bytes")
