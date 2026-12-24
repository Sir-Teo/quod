#!/usr/bin/env python3
"""Makes the tables of this area from one folder with these files:

  ecb_m.csv    https://data-api.ecb.europa.eu/service/data/EXR/M..EUR.SP00.A?format=csvdata&detail=dataonly
  ecb_y.csv    the same with A in place of M: the averages of the years
  hicp.csv     https://data-api.ecb.europa.eu/service/data/HICP/M.U2.N.000000.4D0.INX?format=csvdata&detail=dataonly
  cpi_us.csv   https://raw.githubusercontent.com/datasets/cpi-us/main/data/cpiai.csv
  cdko.csv     https://www.ons.gov.uk/generator?format=csv&uri=/economy/inflationandpriceindices/timeseries/cdko/mm23
  d7bt.csv     the same address with d7bt in place of cdko: the CPI since 1988
  crude-yearly.csv, crude-monthly.csv, gasoline-monthly.csv
               sheet "Data 1" as `year-month,value` of F000000__3a.xls, F000000__3m.xls and EMM_EPMR_PTE_NUS_DPGm.xls in
               https://www.eia.gov/dnav/pet/hist_xls/
  metals-2010.txt, mcs<year>-<gold, silver, copper>.txt
               pdftotext -layout of https://pubs.usgs.gov/sir/2012/5188/sir2012-5188.pdf and of the Mineral Commodity
               Summaries, https://pubs.usgs.gov/periodicals/mcs2026/mcs2026-gold.pdf and so on

  python3 -I tools/build.py <folder>

series.txt: name|m or y for monthly or yearly|first month or year|values, with e behind an estimate
rates.deflate: the size, then by DEFLATE two lines for each currency: code|m or y|first month or year|units of it for one euro
A gap is an empty value.
"""
import csv, os, re, sys, zlib
from decimal import Decimal

D = sys.argv[1]
OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "src")
at = lambda f: open(os.path.join(D, f), encoding="utf-8-sig")
number = lambda t: t[:4].isdigit() and int(t[:4]) * 12 + int(t[5:7]) - 1


def monthly(d):
    """Month number -> text, as the first month and all values with gaps"""
    a, b = min(d), max(d)
    return f"{a // 12}-{a % 12 + 1:02}|" + " ".join(d.get(k, "-") for k in range(a, b + 1))


def yearly(d):
    return f"{min(d)}|" + " ".join(d.get(y, "-") for y in range(min(d), max(d) + 1))


def short(t):
    return f"{Decimal(t).normalize():f}"


out = []
us = {number(r["Date"]): short(r["Index"]) for r in csv.DictReader(at("cpi_us.csv")) if r["Index"]}
out.append("US|m|" + monthly(us))
MONTHS = "JAN FEB MAR APR MAY JUN JUL AUG SEP OCT NOV DEC".split()


def ons(f):
    y, m = {}, {}
    for r in csv.reader(at(f)):
        if re.fullmatch(r"\d{4}", r[0]):
            y[int(r[0])] = Decimal(r[1])
        elif k := re.fullmatch(r"(\d{4}) ([A-Z]{3})", r[0]):
            m[int(k[1]) * 12 + MONTHS.index(k[2])] = Decimal(r[1])
    return y, m


# The long series follows retail prices, which the ONS itself no longer trusts for later years. From 1988 on the consumer
# price index takes its place, and what is older is brought to its height with the averages of 1988
(old_y, old_m), (cpi_y, cpi_m) = ons("cdko.csv"), ons("d7bt.csv")
link = cpi_y[1988] / old_y[1988]
joined = lambda old, new, first: {k: f"{Decimal(f'{v * link:.5g}'):f}" for k, v in old.items() if k < first} | {k: short(v) for k, v in new.items()}
out += ["UK|y|" + yearly(joined(old_y, cpi_y, 1988)), "UK|m|" + monthly(joined(old_m, cpi_m, 1988 * 12))]
out.append("EA|m|" + monthly({number(r["TIME_PERIOD"]): short(r["OBS_VALUE"]) for r in csv.DictReader(at("hicp.csv")) if r["OBS_VALUE"]}))
rows = lambda f: [l.strip().split(",") for l in at(f)]
out.append("oil|y|" + yearly({int(d[:4]): short(v) for d, v in rows("crude-yearly.csv")}))
out.append("oil|m|" + monthly({number(d): short(v) for d, v in rows("crude-monthly.csv")}))
out.append("gasoline|m|" + monthly({number(d): short(v) for d, v in rows("gasoline-monthly.csv")}))
report = at("metals-2010.txt").read()
LINE = {"gold": "Price, dollars per troy", "silver": r"Price,.*average, dollars per troy", "copper": r"(?:U\.S\. producer|Domestic producer), cathode"}
for metal, title in (("gold", "gold"), ("silver", "silver"), ("copper", "U.S. producer copper")):
    part = report[report.index(f"Table 1. Annual average {title} price."):]
    part = part[:part.index("Notes:")]
    d = {int(y): v.replace(",", "") for y, v in re.findall(r"\b(1[89]\d\d|20[01]\d) {2,}([\d,]+\.\d\d)\b", part)}
    for edition in (2016, 2020, 2021, 2023, 2024, 2026):
        t = at(f"mcs{edition}-{metal}.txt").read()
        years = re.search(r"Salient Statistics.*?((?: +20\d\de?){5})", t)[1].split()
        values = re.search(LINE[metal] + r".*?((?: +\d[\d,.]*){5})\s*\n", t)[1].split()
        for y, v in zip(years, values):
            # A later edition replaces the estimate of an earlier one
            d[int(y[:4])] = v.replace(",", "") + ("e" if y.endswith("e") else "")
    out.append(f"{metal}|y|" + yearly({y: short(v.rstrip("e")) + v[len(v.rstrip('e')):] for y, v in d.items()}))
open(os.path.join(OUT, "series.txt"), "w").write("\n".join(out) + "\n")



def rates(f, key):
    d = {}
    for r in csv.DictReader(at(f)):
        if r["OBS_VALUE"] and re.fullmatch("[A-Z]{3}", r["CURRENCY"]):
            # Two digits more than are shown, so that nothing is rounded twice
            d.setdefault(r["CURRENCY"], {})[key(r["TIME_PERIOD"])] = f"{Decimal(f'{Decimal(r['OBS_VALUE']):.8g}').normalize():f}"
    return d


by_month, by_year = rates("ecb_m.csv", number), rates("ecb_y.csv", int)
text = "".join(f"{c}|m|{monthly(d)}\n{c}|y|{yearly(by_year[c])}\n" for c, d in sorted(by_month.items())).encode()
z = zlib.compressobj(9, zlib.DEFLATED, -15)
data = z.compress(text) + z.flush()
open(os.path.join(OUT, "rates.deflate"), "wb").write(len(text).to_bytes(4, "little") + data)
print(len(out), "series;", len(by_month), "currencies,", len(text), "bytes, packed", len(data))
