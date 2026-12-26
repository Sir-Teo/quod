#!/usr/bin/env python3
"""Makes src/events.tsv out of Wikidata (CC0) and the list by hand beside this file.

    python3 build.py FOLDER FORMER.tsv

FOLDER holds `items.jsonl`, one entity a line as {id, label, desc, n: its languages, P: {property: [[rank, value, qualifiers], ..]}}, cut out of
the dump of dumps.wikimedia.org with ranges of the multistream file; `wanted.tsv` (number, title) and `names.tsv` (number, English name
of a place or of a bigger event). FORMER.tsv is an older table that serves as a second witness: it was made from another source.

`events.txt` is the list by hand. A day of it stays if Wikidata says it too, or if its row names the source in which it was looked up;
what has neither is printed and left out. Of all other events the table has only as much of the date as Wikidata and the former table share.
"""
import collections, json, re, sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
D = Path(sys.argv[1])
MONTHS = "January February March April May June July August September October November December".split()


# ---------- dates ----------

def show(d):
    y, m, k, about = d
    return ("about " if about else "") + (f"{k} " if k else "") + (f"{MONTHS[m - 1]} " if m else "") + (f"{-y} BC" if y < 0 else str(y))


def years(t):
    """The years of a short description: `War from 1914 to 1918`, `1805 battle`, `(264–241 BC)`."""
    v = [(int(a), bool(b)) for a, b in re.findall(r"(?<![\d.,])(\d{1,4})(?![\d,.]\d|\d|s\b|th\b|st\b|nd\b|rd\b)(?:[–-]\d+)?( ?BCE?)?", t)]
    out = set()
    bc = any(b for _, b in v)
    for a, b in v:
        out.add(-a if bc else a)
    for a, b in re.findall(r"(\d{4})[–-](\d{2})(?!\d)", t):
        out.add(int(a[:2] + b))
    for a, b in re.findall(r"(\d{1,4})[–-](\d{1,4})", t):
        if len(b) != 2 or len(a) == 2:
            out |= {-int(a), -int(b)} if bc else {int(a), int(b)}
    return out


# ---------- the parts of an event ----------

def broad(r):
    """A conquest or a rising that went on for more than five years is no battle."""
    ends = r[3]
    if r[5] == "battle" and len(ends) == 2 and ends[1][0] - ends[0][0] > 5 and not re.match(r"Battle|Siege", r[1]):
        r[5] = "war"
    return r


KINDS = [
    ("battle", r"(?i)\b(battles?|siege|raid|landings?|fall of|sack of|bombardment|offensive|operation|campaign|invasion|crossing|capture|evacuation|blitz|blockade|charge|attack on|bombing|liberation|encirclement|conquest)\b"),
    ("war", r"(?i)\b(wars?|conflict|crusades?|intifada|insurgency|rebellion|revolt|uprising|mutiny|rising)\b"),
    ("revolution", r"(?i)\b(revolutions?|coup|spring|putsch)\b"),
    ("treaty", r"(?i)\b(treat(y|ies)|peace of|agreement|pact|accords?|protocol|convention|union of|edict|concordat|armistice|charter|act|declaration|constitution|amendment|conference|congress|council|diet|bull|partitions?|capitulation|entente|alliance)\b"),
    ("state", r"(?i)\b(empire|kingdom|dynasty|republic|caliphate|khanate|sultanate|duchy|state|shogunate|principality|confederation|union|emirate|county|federation|horde|reich|electorate|mandate|colony)\b"),
    ("disaster", r"(?i)\b(earthquake|eruption|tsunami|disaster|fire|famine|plague|flood|explosion|hurricane|cyclone|pandemic|flu|crash|accident|flight|sinking|spill|collapse|tunguska event)\b"),
    ("age", r"(?i)\b(age|era|period|renaissance|antiquity|enlightenment|epoque|époque|middle ages|times|years|century|interregnum)\b"),
]


def shift(d):
    """A day of the Julian calendar in the one of today."""
    y, m, k, a = d
    n = y // 100 - y // 400 - 2 - ((m, k) < (3, 1) and y % 100 == 0 and y % 400 != 0)
    f = lambda y, m, k: 365 * (y - (m < 3)) + (y - (m < 3)) // 4 - (y - (m < 3)) // 100 + (y - (m < 3)) // 400 + (153 * ((m + 9) % 12) + 2) // 5 + k
    t = f(y, m, k) + n
    return next((yy, mm, kk, a) for yy in (y, y + 1) for mm in range(1, 13) for kk in range(1, 1 + [31, 28 + (yy % 4 == 0 and (yy % 100 != 0 or yy % 400 == 0)), 31, 30, 31, 30, 31, 31, 30, 31, 30, 31][mm - 1]) if f(yy, mm, kk) == t)


def mine(t):
    """`1989-11-09`, `-0044-03-15`, `1914..1918`, `~1200`"""
    def d(t):
        m = re.fullmatch(r"(~?)(-?)(\d+)(?:-(\d\d))?(?:-(\d\d))?", t)
        return (int(m[2] + m[3]), int(m[4] or 0), int(m[5] or 0), bool(m[1]))
    return [d(p) for p in t.split("..")] if t else []


# Where the group of the former table was wrong
REGROUPED = {"Cold War", "Reconquista", "Mongol conquests", "Great Depression", "Meiji Restoration", "Year Without a Summer", "Reign of Terror", "Boston Marathon bombing", "Oklahoma City bombing", "Manchester Arena bombing", "2015 European migrant crisis", "May 68", "Commonwealth of England", "Fascist Italy", "The Fronde", "Black September", "First Fitna", "Washington Naval Conference", "Sicilian Expedition", "Space Race", "Dissolution of Czechoslovakia", "Old Kingdom of Egypt", "Early Dynastic Period of Egypt", "First Intermediate Period of Egypt", "Late Period of Egypt", "Third Intermediate Period of Egypt", "Great Smog of London", "Ottoman Interregnum"}


def sort_of(title, is_a, desc):
    """By the title, then by what Wikidata calls it, then by the description."""
    kind = next((k for k, r in KINDS if re.search(r, title)), "")
    if re.search(r"(?i)massacre|crisis|attacks?$|genocide|riot|bombings? of|bombings?$|shooting|trials?$|^Dissolution|^Breakup|reunification|unification", title) and not re.search(r"^Battle|Siege", title):
        return "event"
    if title.endswith(" Expedition") and re.search(r"(?i)military|war\b", desc):
        return "battle"
    if kind in ("", "battle", "state", "treaty"):
        for k, r in (("state", r"(?i)historical country|empire|former country|sovereign state|dynasty|kingdom"), ("age", r"(?i)\bera\b|\bage\b|period"), ("disaster", r"(?i)earthquake|eruption|aviation accident|disaster|pandemic|famine|shipwreck|flood|wildfire"), ("treaty", r"(?i)treaty|agreement|council|constitution|\blaw\b|act of|conference|convention"), ("war", r"(?i)\bwar\b|conflict|rebellion|uprising"), ("battle", r"(?i)battle|siege|military operation|campaign")):
            if not kind and any(re.search(r, a) for a in is_a) or k == "state" == kind:
                return k
    if not kind:
        kind = next((k for k, r in KINDS[1:] if k != "state" and re.search(r, desc)), "event")
    return kind


# ---------- what Wikidata says ----------

def moment(v):
    """(year, month, day, calendar) of a time value; None if it is known only to the century."""
    if not (isinstance(v, list) and len(v) == 3 and v[2] in ("J", "G") and v[1] > 8):
        return None
    m = re.match(r"([+-])0*(\d+)-(\d\d)-(\d\d)", v[0])
    return (int(m[1] + m[2]), int(m[3]) if v[1] > 9 else 0, int(m[4]) if v[1] > 10 else 0, v[2]) if m else None


def said(j, p):
    """The values of a property that count: the preferred ones, or all that are not withdrawn. With them, whether they are only about right."""
    v = [s for s in j["P"].get(p, []) if s[0] != "d"]
    v = [s for s in v if s[0] == "p"] or v
    return [(moment(s[1]), any("Q5727902" in q for q in s[2].get("P1480", []))) for s in v if moment(s[1])]


def ends(j):
    """Begin and end: of what lasted, of what existed, or a point in time."""
    for a, b in (("P580", "P582"), ("P571", "P576")):
        a, b = said(j, a), said(j, b)
        if a and b:
            return a[0], b[-1]
        if a and not said(j, "P585"):
            return (a[0],)
    v = said(j, "P585")
    return (v[0],) if v else ()


def witnesses(j):
    """All moments that Wikidata has about it, whatever they are, by both calendars."""
    out = set()
    for p in ("P585", "P580", "P582", "P571", "P576", "P577", "P1619", "P3999", "P527", "P31", "P1366", "P1365", "P793"):
        for s in j["P"].get(p, []):
            if s[0] != "d":
                for m in [moment(s[1]), *(moment(x) for k in ("P585", "P580", "P582") for x in s[2].get(k, []))]:
                    if m:
                        out.add(m[:3])
                        if m[2]:
                            out.add(shift((*m[:3], False))[:3] if m[3] == "J" else back(m[:3]))
    y = years(j["desc"])
    return out | {(a, 0, 0) for a in y} | days_in(j["desc"])


def days_in(t):
    """The days that a description names: `9–10 November 1938`, `from 5 January to 21 August 1968`, `June 30 to July 2, 1934`."""
    out = set()
    M = "|".join(MONTHS)
    for y in re.findall(r"\b\d{4}\b", t):
        for a, b, m in re.findall(rf"(?:(\d{{1,2}})(?: ?[–-] ?| to | and ))?(\d{{1,2}})(?:th|st|nd|rd)? ({M})", t):
            out |= {(int(y), MONTHS.index(m) + 1, int(k)) for k in (a, b) if k}
        for m, a, b in re.findall(rf"({M}) (\d{{1,2}})(?!\d)(?: ?[–-] ?(\d{{1,2}})(?!\d))?", t):
            out |= {(int(y), MONTHS.index(m) + 1, int(k)) for k in (a, b) if k}
        out |= {(int(y), MONTHS.index(m) + 1, 0) for m in re.findall(rf"({M})", t)}
    return out


def back(d):
    """A day of today's calendar in the Julian one."""
    y, m, k = d
    for n in range(0, 20):
        for yy, mm, kk in ((y, m, k - n), (y, m - 1, k - n + 31), (y, m - 1, k - n + 30), (y, m - 1, k - n + 29), (y, m - 1, k - n + 28), (y - 1, 12, k - n + 31)):
            if 1 <= mm <= 12 and 1 <= kk <= 31 and (kk > 0):
                try:
                    if shift((yy, mm, kk, False))[:3] == d:
                        return yy, mm, kk
                except StopIteration:
                    pass
    return d


same = lambda a, b: a[0] == b[0] and all(x == y or 0 in (x, y) for x, y in zip(a[1:3], b[1:3]))
full = lambda d: (d[1] > 0) + (d[2] > 0)


def former(path):
    """The days of the older table, and the groups that this program put its events into."""
    out, group = {}, {}
    for l in Path(path).read_text(encoding="utf-8").splitlines()[3:]:
        c = l.split("\t")
        v = []
        for t in c[2].split(" to "):
            m = re.fullmatch(r"(about )?(?:(\d+) )?(?:([A-Z][a-z]+) )?(\d+)( BC)?(?: old style \((.*)\))?", t)
            v.append(((-1 if m[5] else 1) * int(m[4]), MONTHS.index(m[3]) + 1 if m[3] else 0, int(m[2] or 0), bool(m[1]), bool(m[6])))
        out[c[0]] = v
        group[c[0]] = c[4]
        for n in c[1].split("|"):
            out.setdefault(n, v)
    return out, group


# ---------- the table ----------

def main():
    J = {}
    for l in open(D / "items.jsonl", encoding="utf-8"):
        j = json.loads(l)
        if "P" in j:
            J[j["id"]] = j
    names = dict(l.rstrip("\n").split("\t") for l in open(D / "names.tsv", encoding="utf-8"))
    T = {}
    for l in open(D / "wanted.tsv", encoding="utf-8"):
        q, t = l.rstrip("\n").split("\t")[:2]
        if q in J:
            T[t] = J[q]
    old, group = former(sys.argv[2])
    bare = lambda t: re.sub(r"\s*\((?!\d+ BC)[^)]*\)$", "", t)
    name = lambda q: re.sub(r"\s*\([^)]*\)$", "", names.get(q, ""))
    what = lambda j, p: [n for n in (name(s[1]) for s in j["P"].get(p, []) if s[0] != "d" and isinstance(s[1], str)) if n]

    def place(j):
        v = what(j, "P276")
        if not v:
            v = what(j, "P17") if "Flight" not in j.get("label", "") else []
            return v[0] if len(v) == 1 else ""
        return ", ".join(dict.fromkeys(v)) if len(v) < 3 else ""

    raw = lambda j: [names.get(s[1], "") for s in j["P"].get("P361", []) if s[0] != "d" and isinstance(s[1], str)]
    ABOVE = {"Pacific War": "World War II", "Air raids on Japan": "World War II", "Battle of France": "World War II", "Waterloo campaign": "Hundred Days", "Hundred Days": "Napoleonic Wars", "Western Front": "World War I"}

    def bigger(t, j, desc):
        """What it is a part of, and what that is a part of in turn: a battle of the Eastern Front is one of World War II."""
        out, todo = [], raw(j)
        for n in todo:
            m = re.search(r"World War II?\b", n)
            up = raw(T[n]) if n in T else []
            todo += [x for x in [m and m[0], ABOVE.get(bare(n)), *up] if x and x not in todo and x != t and len(todo) < 12]
        m = re.search(r"World War II?\b", desc)
        if m and re.match(r"Battle|Siege|Operation", t) and m[0] not in todo:
            todo.append(m[0])
        for n in map(bare, todo):
            if n and n not in out and n != bare(t) and not re.match(r"List of|History of|Conflicts in|Terrorism in", n):
                out.append(n)
        return out[:5]

    def row(t, j, v, names, won, note, old_style, sort):
        desc = j["desc"].strip()
        y = {abs(d[0]) for d in v}
        # A description that names other years is about something else, or wrong
        if desc.startswith("Wikimedia") or any(a > 99 and a not in y for a in map(abs, years(desc))):
            desc = ""
        return [j["n"], t, names, v, "" if place(j) == bare(t) else place(j), sort or (group.get(bare(t)) if bare(t) not in REGROUPED else None) or sort_of(t, what(j, "P31"), desc), won or next((f"won by {w}" for w in what(j, "P1346")), ""), bigger(t, j, j["desc"]), desc[:1].upper() + desc[1:], note, old_style]

    rows, ask, seen = [], [], set()
    for l in (HERE / "events.txt").read_text(encoding="utf-8").splitlines():
        if not l or l[0] == "#":
            continue
        c = l.split("\t") + [""] * 7
        t, days, others, won, note, mark, source, site = (x.strip() for x in c[:8])
        seen.add(t)
        me, j = mine(days), T.get(t)
        if not j:
            ask.append(f"{t}: no entity")
            j = {"P": {}, "desc": "", "n": 30}
        w = witnesses(j)
        lone = [show(d) for d in me if not any(same(d, x) and full(x) >= full(d) for x in w)]
        if lone and not source:
            ask.append(f"{t}: nobody says {' and '.join(lone)}; {j['desc']}; Wikidata {[show(x[0][:3] + (x[1],)) for x in ends(j)]}")
            continue
        note = "; ".join(x for x in (note, source and f"source of the date: {source}") if x)
        sort = mark.strip("!J ")
        r = row(t, j, me, others, won, note[:1].upper() + note[1:], "J" in mark, sort or ("age" if len(me) == 2 and me[0][3] and me[1][3] else ""))
        r[0] += 1000
        r[4] = site or r[4]
        rows.append(r)
    skipped = collections.defaultdict(list)
    for t, j in T.items():
        if t in seen:
            continue
        v, o = ends(j), old.get(t) or (old.get(bare(t)) if bare(t) not in T else None)
        if v and o and len(o) == 1 and len(v) == 2 and len({o[0][0], *(d[0] for d, _ in v)}) == 1:
            o = o * 2
        elif v and o and len(o) == 2 and len(v) == 1 and {abs(p[0]) for p in o} == {abs(y) for y in years(j["desc"])}:
            v = [((p[0], 0, 0, "G"), False) for p in o]
        if not v or not o or len(v) != len(o):
            skipped["not in the former table" if not o else "Wikidata has no date" if not v else "one says a day, the other a span"].append(f"{t}: {[show((*d[:3], a)) for d, a in v]}, before {[show(p[:4]) for p in o or []]}; {j['desc']}")
            continue
        got = []
        for (d, about), p in zip(v, o):
            # A Julian day after 1582 in the calendar of today, as the table counts
            x = shift((*d[:3], False))[:3] if d[3] == "J" and d[0] > 1582 and d[2] and not p[4] else d[:3]
            y = next((y for y in (x, d[:3], back(d[:3]) if d[2] and 0 < d[0] else x) if same(y, p[:3])), None)
            if not y and x[0] == p[0]:
                y = (x[0], x[1] if x[1] == p[1] else 0, 0)
            got.append(y and (y[0], y[1] and p[1], y[2] and p[2], about or p[3]))
        if None in got:
            # Two witnesses against one: the description of Wikidata names the years of one of the two
            told = years(j["desc"])
            a, b = [d[0] for d, _ in v], [p[0] for p in o]
            year = next((x for x in (b, a) if len(told) == len(x) and {abs(y) for y in x} == {abs(y) for y in told}), None)
            if not year and all(abs(x - y) <= 10 and x < 1000 for x, y in zip(a, b)):
                got = [(y, 0, 0, True) for y in a]
            elif year:
                got = [(y, 0, 0, p[3]) for y, p in zip(year, o)]
            else:
                skipped["the years differ"].append(f"{t}: {[show((*d[:3], a)) for d, a in v]}, before {[show(p[:4]) for p in o]}; {j['desc']}")
                continue
        if len(got) == 2 and got[0][:3] == got[1][:3]:
            got = got[:1]
        rows.append(broad(row(t, j, got, "", "", "", any(p[4] for p in o), "")))
    rows.sort(key=lambda r: -r[0])
    return rows, ask, skipped


def write(rows):
    used, out = set(), []
    fold = lambda t: re.sub(r"[^\w]+", " ", t.lower()).strip()
    keys, twice = set(), collections.Counter(re.sub(r"\s*\((?!\d+ BC)[^)]*\)$", "", r[1]) for r in rows)
    for r in rows:
        b = re.sub(r"\s*\([^)]*\)$", "", r[1])
        used.add(fold(r[1] if twice[b] > 1 else b))
    for n, t, names, v, where, sort, won, up, desc, note, old in rows:
        key = re.sub(r"\s*\((?!\d+ BC)[^)]*\)$", "", t)
        if key in keys or twice[key] > 1:
            key = t
        keys.add(key)
        more = [x for x in names.split("|") if x]
        # Marks are left out by many, and in many ways
        for x in [key, *more]:
            x = x.replace("–", "-")
            more += [y for y in (x, x.replace("'", ""), x.replace("-", " "), x.replace("-", " ").replace("'", "")) if y.lower() not in {key.lower(), *map(str.lower, more)}][:3]
        for x in (re.sub(r"^(Battle|Siege) of (the )?(.*)$", r"\3 \1", key), re.sub(r"^The ", "", key), re.sub(r"[–-]", " ", key), t):
            if x != key and fold(x) != fold(key) or x == t != key:
                more.append(x)
        names, had = [], {key.lower()}
        for x in more:
            if x == t or x.lower() not in had and (fold(x) not in used or fold(x) in map(fold, (key, *names))):
                used.add(fold(x))
                had.add(x.lower())
                names.append(x)
        if len(v) == 2 and v[0][0] == v[1][0] and v[0][1] and not v[0][2] and not v[1][1]:
            v = v[1:]  # "August 1945 to 1945" says no more than the year
        d = " to ".join(show(x) if not (old and x[2]) else f"{show(x)} old style ({show(shift(x))})" for x in v)
        out.append("\t".join((key, "|".join(names), d, where, sort, won, desc, "; ".join(up), note)))
    return out


if __name__ == "__main__":
    rows, ask, skipped = main()
    print("\n".join(ask))
    for k, v in skipped.items():
        print(f"== {k}: {len(v)}", *v, sep="\n  ")
    print(len(rows), "events;", collections.Counter(r[5] for r in rows))
    head = "#edition\t2026-12\n#source\tWikidata, dump of December 2026; the best known events compared with a list by hand, whose remarks name other sources\tCC0 1.0\t2026-12-25\nkey\tnames\tEventDate:Text:event date,date of the event\tEventSite:Text:site of the event\tEventSort:Text:sort of event\tEventOutcome:Text:event outcome\tEventAbout:Text:short description of the event\tEventPart:Text:bigger event around it\tEventNote:Text:remark on the event\n"
    (HERE.parent / "src" / "events.tsv").write_text(head + "\n".join(write(rows)) + "\n", encoding="utf-8")
