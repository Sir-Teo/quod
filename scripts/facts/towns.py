#!/usr/bin/env python3
"""Make crates/quod-facts/data/towns.txt: every town of 15,000 people or more and the smaller ones that many languages
have a name for, with the zone whose time it keeps and, in four countries, the state or part it lies in.

    python3 -m venv v && v/bin/pip install geonamescache
    v/bin/python scripts/facts/towns.py crates/quod-facts/data

`geonamescache` carries the files cities1000 and cities15000 of GeoNames (CC BY 4.0).
"""
import collections, importlib.metadata, json, os, sys, unicodedata
import geonamescache

DATA = os.path.join(os.path.dirname(geonamescache.__file__), "data")
load = lambda n: list(json.load(open(os.path.join(DATA, n), encoding="utf-8")).values())
# A smaller town is in the table if GeoNames knows so many names for it, or if it is one of these places to travel to
NAMES = 15
WANTED = {tuple(w.split(" ", 1)) for w in """FR Chamonix-Mont-Blanc|FR Val-d'Isère|CH St. Moritz|CH Verbier|CH Grindelwald|CH Ascona|AT Kitzbühel|AT Lech|DE Oberstdorf|IT Cortina d'Ampezzo|IT Amalfi|IT Portofino
IT Monterosso al Mare|GR Oía|US Sedona|US Utqiagvik|US Provincetown|CA Tofino|CA Jasper|GB Keswick|GB Windermere|GB St Ives|GB Whitby|GB Portree|NO Svolvær|NZ Wanaka|NZ Te Anau|AU Byron Bay""".replace("\n", "|").split("|")}
PARTS = {("CA", k): v for k, v in {"01": "Alberta;AB", "02": "British Columbia;BC", "03": "Manitoba;MB", "04": "New Brunswick;NB", "05": "Newfoundland and Labrador;NL", "07": "Nova Scotia;NS", "08": "Ontario;ON", "09": "Prince Edward Island;PE", "10": "Quebec;QC", "11": "Saskatchewan;SK", "12": "Yukon;YT", "13": "Northwest Territories;NT", "14": "Nunavut;NU"}.items()}
PARTS |= {("AU", k): v for k, v in {"01": "Australian Capital Territory;ACT", "02": "New South Wales;NSW", "03": "Northern Territory;NT", "04": "Queensland;QLD", "05": "South Australia;SA", "06": "Tasmania;TAS", "07": "Victoria;VIC", "08": "Western Australia;WA"}.items()}
PARTS |= {("GB", k): v for k, v in {"ENG": "England;", "SCT": "Scotland;", "WLS": "Wales;", "NIR": "Northern Ireland;"}.items()}
PARTS |= {("US", s["code"]): f"{s['name']};{s['code']}" for s in load("us_states.json")}


def plain(s):
    return "".join(c for c in unicodedata.normalize("NFD", s) if not unicodedata.combining(c)).lower()


def main(out):
    large = load("cities15000.json")
    known = {t["geonameid"] for t in large}
    small = [t for t in load("cities1000.json") if t["geonameid"] not in known and (len(t["alternatenames"]) >= NAMES or (t["countrycode"], t["name"]) in WANTED)]
    capitals = {(f[2], f[0]) for f in (l.rstrip("\n").split("\t") for l in open(f"{out}/cities.tsv", encoding="utf-8")) if len(f) > 6 and f[6] == "c"}
    groups = collections.defaultdict(list)
    for t in sorted(large + small, key=lambda t: (-t["population"], t["name"])):
        land = t["countrycode"]
        if not t["timezone"] or not t["population"]:
            continue
        g = groups[t["timezone"], land, PARTS.get((land, t["admin1code"]), "")]
        # The same town twice, as a place and as a district of itself
        if not any(plain(o["name"]) == plain(t["name"]) and abs(o["latitude"] - t["latitude"]) + abs(o["longitude"] - t["longitude"]) < 0.5 for o in g):
            g.append(t)
    with open(f"{out}/towns.txt", "w", encoding="utf-8") as f:
        f.write(f"# GeoNames, CC BY 4.0, through geonamescache {importlib.metadata.version('geonamescache')}, made by scripts/facts/towns.py\n")
        f.write("# = zone, country, state; then town, latitude, longitude, people, * for a capital\n")
        for (zone, land, part), g in sorted(groups.items()):
            f.write(f"={zone}\t{land}\t{part}\n")
            for t in sorted(g, key=lambda t: (t["name"], -t["population"])):
                star = "*" if (land, t["name"]) in capitals else ""
                f.write(f"{t['name']}\t{t['latitude']:.2f} {t['longitude']:.2f} {t['population']}{star}\n")
    print(sum(map(len, groups.values())), "towns in", len(groups), "groups")


main(sys.argv[1])
