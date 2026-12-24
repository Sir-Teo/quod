"""Makes src/zones.txt: which place keeps which time, and when its clocks were and will be changed.

    python -m venv v && v/bin/pip install tzdata geonamescache
    v/bin/python areas/clock/tools/zones.py > areas/clock/src/zones.txt

`tzdata` is the time zone database of IANA (public domain), compiled; `geonamescache` carries cities1000 and cities15000 of
GeoNames (CC BY 4.0). For a new edition run it again; `--check FILE` only compares.
"""
import datetime, importlib.metadata, json, os, struct, sys, unicodedata
import geonamescache, tzdata

BASE = os.path.join(os.path.dirname(tzdata.__file__), "zoneinfo")
CITIES = os.path.join(os.path.dirname(geonamescache.__file__), "data")
START = int(datetime.datetime(2000, 1, 1, tzinfo=datetime.timezone.utc).timestamp())
LARGE = 300_000
WHERE = {"US": 200_000} | dict.fromkeys(["GB", "CA", "AU", "NZ", "IE"], 100_000)

def zone(name):
    """Transitions as (moment, type), the types as (offset, summer time?, letters), and the rule for all later years."""
    d = open(os.path.join(BASE, name), "rb").read()
    head = lambda o: struct.unpack(">6l", d[o + 20:o + 44])
    ut, std, leap, n, kinds, chars = head(0)
    o = 44 + n * 5 + kinds * 6 + chars + leap * 8 + std + ut
    ut, std, leap, n, kinds, chars = head(o)
    o += 44
    at = struct.unpack(f">{n}q", d[o:o + 8 * n]); o += 8 * n
    to = d[o:o + n]; o += n
    raw = [struct.unpack(">lbB", d[o + 6 * k:o + 6 * k + 6]) for k in range(kinds)]; o += 6 * kinds
    letters = d[o:o + chars]; o += chars + leap * 12 + std + ut
    kind = [(a, b, letters[c:letters.index(b"\0", c)].decode()) for a, b, c in raw]
    return list(zip(at, (kind[k] for k in to))), kind[0], d[o:].strip().decode()

def base36(n):
    s = ""
    while True:
        s, n = "0123456789abcdefghijklmnopqrstuvwxyz"[n % 36] + s, n // 36
        if n == 0:
            return s

def history(name):
    at, first, rule = zone(name)
    for t, k in at:
        if t <= START:
            first = k
    later = [(t, k) for t, k in at if t > START]
    kinds = [first]
    for _, k in later:
        if k not in kinds:
            kinds.append(k)
    assert all((t - START) % 60 == 0 for t, _ in later) and len(kinds) < 10, name
    return rule, ";".join(f"{a} {b} {c}" for a, b, c in kinds), " ".join(f"{base36((t - START) // 60)}{kinds.index(k)}" for t, k in later)

def table(name):
    return [l.rstrip("\n").split("\t") for l in open(os.path.join(BASE, name), encoding="utf-8") if not l.startswith("#")]

def main():
    load = lambda n: list(json.load(open(os.path.join(CITIES, n), encoding="utf-8")).values())
    lands, small = load("countries.json"), load("cities1000.json")
    home = {}  # zone to country
    for code, _, name, *_ in table("zone.tab"):
        home.setdefault(name, code)
    capitals = {(c["iso"], c["capital"]) for c in lands}
    towns, called = {}, {}
    for c in small:
        capital = (c["countrycode"], c["name"]) in capitals
        if capital or c["population"] >= WHERE.get(c["countrycode"], LARGE):
            called.setdefault(c["name"], []).append((-c["population"], c["timezone"], capital))
    for name, v in called.items():
        v.sort()
        # Whoever says London means the one that is five times as large as the other, or a capital that is larger
        clear = len(v) > 1 and (v[0][2] or v[0][0] <= 5 * v[1][0])
        for n, z, _ in v[:1] if clear else v:
            towns.setdefault(z, []).append((n, name.replace(";", " ")))
    same = {}
    for name in home:
        same.setdefault(history(name), []).append(name)
    out = [f"#edition\t{tzdata.IANA_VERSION}", "#source\tIANA Time Zone Database\tpublic domain", f"#source\tGeoNames\tCC BY 4.0\tthrough geonamescache {importlib.metadata.version('geonamescache')}",
           "# = rule for later years, kinds of time (seconds from universal time, summer time?, letters), changes since 2000",
           "# then the zones that keep this time: name, country, large towns", "# + code of a country and its name; * part of a country and its zones"]
    for (rule, kinds, at), names in sorted(same.items(), key=lambda x: sorted(x[1])[0]):
        out.append(f"=\t{rule}\t{kinds}\t{at}")
        for n in sorted(names):
            own = n.split("/")[-1].replace("_", " ")
            seen = []
            for _, t in sorted(towns.pop(n, [])):
                if t != own and t not in seen:
                    seen.append(t)
            out.append(f"{n}\t{home[n]}\t{';'.join(seen)}")
    assert not towns, towns.keys()
    for c in sorted(lands, key=lambda c: c["iso"]):
        out.append(f"+\t{c['iso']}\t{c['name']}")
    states = {("US", c["code"]): c["name"] for c in load("us_states.json")}
    states |= {("AU", f"{k + 1:02}"): n for k, n in enumerate(["Australian Capital Territory", "New South Wales", "Northern Territory", "Queensland", "South Australia", "Tasmania", "Victoria", "Western Australia"])}
    states |= {("CA", k): n for k, n in {"01": "Alberta", "02": "British Columbia", "03": "Manitoba", "04": "New Brunswick", "05": "Newfoundland and Labrador", "07": "Nova Scotia", "08": "Ontario", "09": "Prince Edward Island", "10": "Quebec", "11": "Saskatchewan", "12": "Yukon"}.items()}
    zones = {}
    for c in small:
        key = (c["countrycode"], c["admin1code"])
        if key in states:
            z = zones.setdefault(key, {})
            z[c["timezone"]] = z.get(c["timezone"], 0) + c["population"]
    for key, name in sorted(states.items()):
        if key in zones and name not in ("Victoria",):
            out.append(f"*\t{name}\t{';'.join(sorted(zones[key], key=lambda z: -zones[key][z]))}")
    text = "\n".join(out) + "\n"
    if "--check" in sys.argv:
        sys.exit(open(sys.argv[-1], encoding="utf-8").read() != text and "the table differs from what is made today")
    sys.stdout.write(text)

main()
