"""Survivors and years to live from the text of the report: pdftotext -layout nvsr75-05.pdf us.txt; python3 -I life.py us.txt ../src/life.txt
National Vital Statistics Reports 75-5, United States Life Tables, 2024 (August 2026), a work of the US government."""
import re, sys
at, columns = None, {}
for line in open(sys.argv[1], encoding="utf-8"):
    if m := re.match(r"\s*Table (\d+)\. Life table for ", line): at = int(m[1])
    m = re.match(r"\s*(\d+)(?:–\d+|\s+and older)[. ]*\s+(\d\.\d{6})\s+([\d,]+)\s+([\d,]+)\s+([\d,]+)\s+([\d,]+)\s+([\d.]+)\s*$", line)
    if m and at in (1, 2, 3): columns.setdefault(at, {})[int(m[1])] = (int(m[3].replace(",", "")), m[7], float(m[2]))
for t in columns.values():
    assert sorted(t) == list(range(101))
    # The chance to die and the survivors were printed apart: they have to agree
    assert all(abs(t[a][0] * (1 - t[a][2]) - t[a + 1][0]) <= 1.6 for a in range(100))
with open(sys.argv[2], "w") as f:
    f.writelines(f"{a} " + " ".join(f"{columns[k][a][0]} {columns[k][a][1]}" for k in (1, 2, 3)) + "\n" for a in range(101))
