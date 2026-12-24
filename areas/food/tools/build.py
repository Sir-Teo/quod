#!/usr/bin/env python3
"""Makes ../src/foods.txt and ../src/figures.txt from names.txt and two files of USDA FoodData Central.

  python3 -I build.py names.txt <sr_legacy folder> <foundation folder> ../src/foods.txt ../src/figures.txt

foods.txt says what there is, which every question may want to know; the line with
the same number in figures.txt holds the figures and the portions, which only an
answer about food needs.
Both folders are the unzipped CSV files of https://fdc.nal.usda.gov/download-datasets
(SR Legacy, April 2018; Foundation Foods). A figure the USDA does not give stays
empty: it is not nought. Prints every line of names.txt that fits no food or
more than one, and foods whose energy does not agree with what they are made of.
"""
import csv, re, sys
from collections import defaultdict

names_file, sr, fnd, out, figures = sys.argv[1:6]
# The order of the figures in a line; src/data.rs has the same order.
NUTRIENTS = [1008, 1003, 1004, 1005, 1079, 2000, 1258, 1292, 1293, 1253, 1051,
             1093, 1087, 1089, 1090, 1091, 1092, 1095, 1098, 1101, 1103,
             1106, 1162, 1114, 1109, 1185, 1165, 1166, 1167, 1170, 1175, 1190, 1178,
             1057, 1018]
# Foundation foods give these figures under other numbers.
SAME = {2047: 1008, 1063: 2000, 1085: 1004, 1177: None}

def rows(folder, name):
    with open(f"{folder}/{name}.csv", newline="", encoding="utf-8") as f:
        yield from csv.DictReader(f)

def load(folder, kinds):
    food = {r["fdc_id"]: r for r in rows(folder, "food") if r["data_type"] in kinds}
    facts, portions = defaultdict(dict), defaultdict(list)
    for r in rows(folder, "food_nutrient"):
        if r["fdc_id"] in food and r["amount"]:
            n = int(r["nutrient_id"])
            if n in SAME:
                if SAME[n]: facts[r["fdc_id"]].setdefault(SAME[n], float(r["amount"]))
            else: facts[r["fdc_id"]][n] = float(r["amount"])
    unit = {r["id"]: r["name"] for r in rows(folder, "measure_unit")} if kinds == {"foundation_food"} else {}
    for r in rows(folder, "food_portion"):
        if r["fdc_id"] in food:
            u = unit.get(r["measure_unit_id"], "")
            u = "" if u == "undetermined" else u
            label = " ".join(x for x in (u, r["portion_description"], r["modifier"]) if x)
            if float(r["amount"] or 0) == 0: continue  # a half, rounded away in the CSV
            portions[r["fdc_id"]].append((float(r["amount"]), label, float(r["gram_weight"])))
    return food, facts, portions

SR, FD = load(sr, {"sr_legacy_food"}), load(fnd, {"foundation_food"})

def find(want, food):
    head, _, tail = want.partition("...")
    head, tail = head.strip().lower(), tail.strip().lower()
    hits = [(r["description"], i) for i, r in food.items() if r["description"].lower().startswith(head) and tail in r["description"].lower()]
    exact = [h for h in hits if h[0].lower() == want.lower()]
    return exact or sorted(hits, key=lambda h: len(h[0]))

def tidy(label):
    s = re.sub(r"\s+", " ", label.replace("|", " ").replace(";", ",").replace("=", " ")).strip().lower()
    s = re.sub(r"\btablespoons?\b", "tbsp", s); s = re.sub(r"\bteaspoons?\b", "tsp", s)
    s = re.sub(r"^fl(uid)? oz\b", "floz", s)
    return s

# Portions that are only another weight, or belong to a shop or a label.
DROP = re.compile(r"^(?:oz\b|lb\b|serving\b|nlea|package yields|individual|portion|yield|cubic inch|cu in|unit\b|racc|piece, cooked, excl|piece, cooked \(yield)")

def short(x):
    return "" if x is None else f"{x:.4g}" if x < 1000 else f"{x:.0f}"

used, lines, amounts, bad = {}, [], [], 0
for number, line in enumerate(open(names_file, encoding="utf-8"), 1):
    line = line.strip()
    if not line or line.startswith("#"): continue
    m = re.match(r"(.*?) =([F?]?) (.*?)(?: @ (.*))?$", line)
    names, mark, want, piece = m.groups()
    names = [n.strip() for n in names.split(",")]
    food, facts, portions = FD if mark == "F" else SR
    hits = find(want, food)
    if not hits:
        print("NONE", number, line); bad += 1; continue
    if len(hits) > 1:
        print("MANY", number, names[0], "->", hits[0][0], f"(of {len(hits)})")
    desc, fid = hits[0]
    f, ps = facts[fid], []
    for amount, label, grams in portions[fid]:
        label = tidy(label)
        if not label or DROP.match(label) and not (piece and label.startswith(piece)): continue
        g = grams / amount
        if label == "slice" and g > 130 and "bread" in food[fid]["description"].lower(): continue  # a slice of 139 g is no slice of bread
        if any(p[0] == label for p in ps): continue
        ps.append((label, g))
    # The piece meant by "one" comes first and carries a star.
    if piece and piece != "none":
        fit = [p for p in ps if p[0].startswith(piece.lower())] or [p for p in ps if all(w in p[0] for w in piece.lower().split())]
        if not fit: print("PIECE", number, names[0], "@", piece, "|", [p[0] for p in ps]); bad += 1
        else: ps.remove(fit[0]); ps.insert(0, ("*" + fit[0][0], fit[0][1]))
    kcal, p, fat, c, alc = (f.get(k, 0) for k in (1008, 1003, 1004, 1005, 1018))
    if 1008 not in f: print("NO ENERGY", names[0], desc)
    guess = 4 * p + 9 * fat + 4 * c + 7 * alc
    if abs(kcal - guess) > 0.2 * kcal + 15: print("ENERGY", names[0], kcal, round(guess), desc)
    if fid in used and not piece: print("TWICE", names[0], "and", used[fid], desc)
    used[fid] = names[0]
    desc = desc.replace(" (Includes foods for USDA's Food Distribution Program)", "").replace("|", " ")
    lines.append("|".join([",".join(names), desc, fid, food[fid]["food_category_id"]]))
    amounts.append("|".join([",".join(short(f.get(n)) for n in NUTRIENTS).rstrip(","), ";".join(f"{a}={short(g)}" for a, g in ps)]))
for name, what in ((out, lines), (figures, amounts)):
    with open(name, "w", encoding="utf-8") as f: f.write("\n".join(what) + "\n")
print(len(lines), "foods,", len(used), "of them different,", sum(len(x) + 1 for x in lines + amounts), "bytes,", bad, "to repair")
