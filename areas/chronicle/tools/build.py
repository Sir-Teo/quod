#!/usr/bin/env python3
"""Makes src/events.tsv out of articles of the English Wikipedia, the short descriptions of its articles and a list by hand.

    python3 build.py FOLDER

FOLDER holds `pages.jsonl` (one article a line: `t` its title, `x` its text; dump of 3 December 2026, taken with ranges of
the multistream file so that only the needed parts are loaded), `cand.tsv` (languages, Wikidata number, title, short
description) and `items.jsonl` (what Wikidata says, as far as it was read). `events.txt` beside this file is the list by hand.

A day stays only if two say it: the infobox or the text of the article, and the list by hand or the short description. Wikidata is
only printed beside a disagreement. Where the infobox and
the short description have different years the event is left out, and what was left out is printed.
"""
import collections, html, json, re, sys
from pathlib import Path

HERE = Path(__file__).resolve().parent
D = Path(sys.argv[1])
MONTHS = "January February March April May June July August September October November December".split()
MON = "|".join(MONTHS)


# ---------- wikitext ----------

def close(x, i):
    """The end of the braces that begin at i."""
    n = 0
    for m in re.finditer(r"\{\{|\}\}", x[i:]):
        n += 1 if m[0] == "{{" else -1
        if n == 0:
            return i + m.end()
    return len(x)


def split(x):
    """The parts of a template between bars that are not inside of anything."""
    out, n, last = [], 0, 0
    for m in re.finditer(r"\{\{|\}\}|\[\[|\]\]|\|", x):
        if m[0] == "|":
            if n == 0:
                out.append(x[last:m.start()])
                last = m.end()
        else:
            n += 1 if m[0] in ("{{", "[[") else -1
    return out + [x[last:]]


def bare(x):
    x = re.sub(r"<!--.*?-->", "", x, flags=re.S)
    x = re.sub(r"<ref[^>/]*/>|<ref.*?</ref>", "", x, flags=re.S)
    return html.unescape(x)


def infobox(x):
    x = bare(x)
    m = re.search(r"\{\{\s*[Ii]nfobox\s+([^\n|]*)", x)
    if not m:
        return "", {}
    f = {}
    for p in split(x[m.start() + 2:close(x, m.start()) - 2])[1:]:
        k, _, v = p.partition("=")
        if v.strip():
            f.setdefault(k.strip().lower(), v.strip())
    return m[1].strip().lower(), f


def template(m):
    a = [p.strip() for p in split(m)]
    name = a[0].lower()
    v = [p for p in a[1:] if not re.match(r"[a-z_ ]+=", p, re.I)]
    if re.match(r"(start( |-)?(and end )?dates?|end date|date|start and end date|start-date|film date)", name) and v and re.fullmatch(r"\d{1,4}", v[0]):
        n = [int(p) for p in v if re.fullmatch(r"\d{1,4}", p)]
        bc = " BC" if any(p in ("BC", "BCE") for p in v) else ""
        d = lambda n: (f"{n[2]} {MONTHS[n[1] - 1]} {n[0]}" if len(n) > 2 else f"{MONTHS[n[1] - 1]} {n[0]}" if len(n) > 1 else str(n[0])) + bc
        return d(n[:3]) if "end dates" not in name and "and end" not in name or len(n) < 4 else d(n[:3]) + " – " + d(n[3:6]) if len(n) == 6 else d(n[:2]) + " – " + d(n[2:4]) if len(n) == 4 else "?"
    if re.match(r"(start|end|date)", name) and v:
        return v[0]
    if name in ("circa", "c.", "ca.", "c", "ca", "circa/sandbox"):
        return "c. " + (v[0] if v else "") + (" – c. " + v[1] if len(v) > 1 else "")
    if name in ("snd", "spnd", "spaced ndash", "ndash", "spaced en dash", "en dash", "nbndash", "dash"):
        return " – "
    if name in ("nbsp", "space", "thinsp"):
        return " "
    if name in ("nowrap", "nobreak", "nobr", "nwr", "small", "ubl", "ublist", "unbulleted list", "plainlist", "plain list", "bulleted list", "flatlist", "longitem", "bold", "b", "no bold", "nobold", "tooltip", "abbr", "center", "hlist", "resize", "big", "flagu", "flagcountry", "flag", "flagdeco", "flagicon", "lang", "langx", "native name", "transliteration", "avoid wrap", "tree list", "collapsible list", "treelist"):
        if name in ("flagdeco", "flagicon"):
            return ""
        if name in ("lang", "langx", "native name", "transliteration"):
            return v[-1] if v else ""
        return "\n".join(v[:1] if name in ("flag", "flagcountry", "flagu", "abbr", "tooltip") else v)
    if name in ("okina", "'"):
        return "'"
    if name in ("oldstyledate", "old style date"):
        return f"OS {v[0]} {v[1]}" if len(v) > 1 else "OS"
    return ""


def plain(x):
    for _ in range(8):
        y = re.sub(r"\{\{([^{}]*)\}\}", lambda m: template(m[1]), x)
        if y == x:
            break
        x = y
    x = re.sub(r"\[\[(?:File|Image):[^\]]*\]\]", "", x)
    x = re.sub(r"\[\[(?:[^\]|]*\|)?([^\]]*)\]\]", r"\1", x)
    x = re.sub(r"<br\s*/?>", "\n", x)
    x = re.sub(r"<[^>]+>", "", x)
    x = re.sub(r"'{2,}", "", x)
    return re.sub(r"[ \t\xa0\u202f\u2009]+", " ", x).strip()


# ---------- dates ----------

def day(y, m=0, d=0, bc=False, about=False):
    return (-int(y) if bc else int(y), MONTHS.index(m) + 1 if m else 0, int(d) if d else 0, about)


ERA = r"(?: ?(BCE?|AD|CE))?"
C = r"((?:c\.|ca\.|circa|about|around) ?)?"
ONE = [
    (rf"(\d{{1,2}}) ({MON}),? {C}(?:AD )?(\d{{1,4}}){ERA}", lambda g: (g[3], g[1], g[0], g[4], g[2])),
    (rf"({MON}) (\d{{1,2}}),? {C}(?:AD )?(\d{{1,4}}){ERA}", lambda g: (g[3], g[0], g[1], g[4], g[2])),
    (rf"({MON}),? {C}(?:AD )?(\d{{1,4}}){ERA}", lambda g: (g[2], g[0], 0, g[3], g[1])),
    (rf"{C}(?:AD )?(\d{{1,4}}){ERA}(?!\d|s\b|th|st|nd|rd| ?(?:{MON}))", lambda g: (g[1], 0, 0, g[2], g[0])),
]
HALF = [(rf"(\d{{1,2}}) ({MON})", lambda g: (g[1], g[0])), (rf"({MON}) (\d{{1,2}})", lambda g: (g[0], g[1])), (rf"({MON})", lambda g: (g[0], 0)), (r"(\d{1,2})", lambda g: (None, g[0]))]
TO = r"\s*(?:–|—|-|−|to|until|and|/)\s*"


def one(t):
    for r, f in ONE:
        m = re.match(r, t)
        if m:
            y, mo, d, era, c = f([g if g else "" for g in m.groups()])
            if len(y) < 3 and not era and not re.match(r"AD|c", t):
                return None, 0, ""
            return day(y, mo, d, era.startswith("BC"), bool(c)), m.end(), era
    return None, 0, ""


def dates(t):
    """Begin and end, as the first words of a date field say them; None if they say it in another way."""
    t = re.sub(r"^(OS )?[*() ]+", "", t.strip()).replace("\n", " ")
    t = re.sub(r"^(?:from |between )", "", t, flags=re.I)
    # July 1–3, 1863
    m = re.match(rf"({MON}) (\d{{1,2}}){TO}(\d{{1,2}}),? (\d{{3,4}}){ERA}", t)
    if m:
        a, b = (day(m[4], m[1], k, (m[5] or "").startswith("BC")) for k in (m[2], m[3]))
        return (a, b) if a < b else None
    a, n, era = one(t)
    if a:
        m = re.match(TO, t[n:])
        if m:
            b, k, e = one(t[n + m.end():])
            if b:
                if e.startswith("BC") and not era and b[0] < 0:
                    a = (-abs(a[0]), *a[1:])
                # 1914–18
                if 0 < b[0] < 100 and a[0] > 1000 and not b[1]:
                    b = (a[0] - a[0] % 100 + b[0], *b[1:])
                return (a, b) if b[:3] > a[:3] or b[0] > a[0] else None
        return a, None
    # 1–3 July 1863, 28 June – 4 July 1862, April – May 1940
    for r, f in HALF:
        m = re.match(r + TO, t)
        if m:
            b, _, _ = one(t[m.end():])
            if b and b[1]:
                mo, d = f(m.groups())
                a = (b[0], MONTHS.index(mo) + 1 if mo else b[1], int(d or 0), b[3])
                return (a, b) if a[1:3] < b[1:3] else None
    return None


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

def told(lead, d):
    """Whether the text of the article says this day too, in one of the two orders."""
    y, m, k, _ = d
    if not k:
        return True
    a, b = f"{k} {MONTHS[m - 1]}", f"{MONTHS[m - 1]} {k}"
    return any(re.search(rf"(?<!\d){t}(?!\d)", lead) for t in (a, b)) or bool(re.search(rf"(?<!\d){k}\s?[–-]\s?\d+ {MONTHS[m - 1]}|(?<!\d)\d+\s?[–-]\s?{k} {MONTHS[m - 1]}|{MONTHS[m - 1]} \d+\s?[–-]\s?{k}(?!\d)|{MONTHS[m - 1]} {k}\s?[–-]", lead))


def lead(x):
    x = bare(x)
    i = x.find("'''")
    return plain(x[max(i, 0):max(i, 0) + 9000])


def place(f):
    t = plain(f.get("location") or f.get("place") or f.get("location_signed") or f.get("country") or f.get("site") or "")
    t = re.sub(r"\([^()]*\)|\[[^\]]*\]", "", t.lstrip("* \n").split("\n")[0])
    t = re.sub(r"\s+,", ",", re.sub(r"\s+", " ", t)).strip(" ,;:.*")
    return t if 2 < len(t) < 90 and not re.search(r"[{}|=]|https?|°|present-day$|See ", t) and t[0].isupper() else ""


def result(f):
    t = plain(f.get("result") or f.get("outcome") or "").lstrip("* \n").split("\n")[0]
    t = re.split(r"(?<=[a-z])(?=[A-Z])|,? see\b", re.sub(r"\([^()]*\)|\[[^\]]*\]", "", t))[0].strip(" ,;:.*")
    return t if 5 < len(t) < 90 and re.search(r"(?i)victory|defeat|stalemate|inconclusive|indecisive|draw\b|armistice|ceasefire|status quo", t) and not re.search(r"[{}|=]|See |https?", t) else ""


def part(f):
    t = bare(f.get("part_of") or f.get("partof") or "")
    return [re.sub(r"\s*\(.*\)", "", m).split("#")[0] for m in re.findall(r"\[\[([^\]|]*)", t) if m and ":" not in m and len(m) < 60][:4]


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


def sort_of(title, box, desc, up):
    if re.search(r"earthquake|occurrence|wildfire|famine|disease|disaster", box):
        return "disaster"
    if "country" in box or box == "former subdivision":
        return "state"
    if "historical era" in box:
        return "age"
    if re.search(r"treaty|council|legislation|document|constitution|summit", box):
        return "treaty"
    kind = next((k for k, r in KINDS if re.search(r, title)), "")
    if "military conflict" in box:
        return kind if kind in ("battle", "war", "revolution") else "event" if re.search(r"(?i)massacre|crisis|attack|genocide|riot|days|march", title) else "battle" if up else "war"
    # Only the title says of anything else that it was a war or a battle
    kind = kind or next((k for k, r in KINDS[3:] if re.search(r, desc or "")), "event")
    return "event" if kind == "state" else kind


WANTED = r"conflict|event|attack|treaty|council|famine|earthquake|country|former|era$|historical|occurrence|summit|outbreak|disaster|wildfire|document|crisis|strike|protest|legislation|constitution"
BRITISH = r"England|English|Scot|Brit|Irish|Ireland|London|Wales|colon|Massachusetts|Virginia"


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


def main():
    P = {}
    for l in open(D / "pages.jsonl", encoding="utf-8"):
        j = json.loads(l)
        P[j["t"]] = j["x"]
    W = {}
    for l in open(D / "items.jsonl", encoding="utf-8"):
        j = json.loads(l)
        W[j["t"]] = j
    cand = {}
    for l in open(D / "cand.tsv", encoding="utf-8"):
        n, q, t, d = l.rstrip("\n").split("\t")
        cand[t] = (int(n), d)
    rows, ask = [], []
    seen = set()
    for l in (HERE / "events.txt").read_text(encoding="utf-8").splitlines():
        if not l or l[0] == "#":
            continue
        # title, days, other names, who won, a remark, ! and perhaps the sort if the days are settled, or J for the Julian calendar after 1582
        c = l.split("\t") + [""] * 5
        t, days, names, won, note, mark = (x.strip() for x in c[:6])
        seen.add(t)
        box, f = infobox(P.get(t, ""))
        info = dates(plain(f.get("date") or f.get("date_signed") or f.get("date_created") or f.get("event_date") or ""))
        info = [x for x in info if x] if info else []
        me = mine(days)
        n, desc = cand.get(t, (30, ""))
        lead_ = lead(P.get(t, ""))
        why = ""
        if "!" not in mark and "J" not in mark:
            if info and me:
                same = lambda a, b: a[0] == b[0] and (a[1] == b[1] or 0 in (a[1], b[1])) and (a[2] == b[2] or 0 in (a[2], b[2]))
                if len(info) != len(me) or not all(map(same, info, me)):
                    why = f"infobox {' to '.join(map(show, info))}, list {' to '.join(map(show, me))}"
            elif t not in P:
                why = "the article was not read"
            elif me and not all(told(lead_, x) for x in me):
                why = f"no infobox, and the text does not say {' to '.join(map(show, me))}"
            elif not me and not info:
                why = "no day at all"
            elif not me:
                me = info
        if why:
            w = W.get(t)
            ask.append(f"{t}: {why}" + (f"; Wikidata {[(p, v[1][0]) for p in ('P585', 'P580', 'P582') for v in w['P'].get(p, [])]}" if w else "") + f"; {desc}")
            continue
        # Two estimated years are the limits of an age
        sort = mark[1:] or ("age" if len(me) == 2 and me[0][3] and me[1][3] else sort_of(t, box, desc, part(f)))
        rows.append([n + 1000, t, names, me, place(f), sort, result(f) or won, part(f), desc, note, "J" in mark])
    skipped = collections.Counter()
    for t, (n, desc) in cand.items():
        if t in seen or t not in P:
            continue
        box, f = infobox(P[t])
        # Crimes against one person are nobody's business here, unless the list by hand has them
        if re.match(r"(Murder|Killing|Death|Disappearance|Kidnapping|Trial|Shooting|Execution|Rape)s? of", t) or not re.search(WANTED, box) or re.search(r"sport|football|recurring|music|media|election|athletic|games|unit|organi", box):
            skipped["not an event"] += 1
            continue
        said = years(desc)
        if "country" in box or "former" in box:
            a, b = (plain(f.get(k, "")).split("\n")[0] for k in ("year_start", "year_end"))
            a, b = one(re.sub(r"^AD ", "", a))[0], one(re.sub(r"^AD ", "", b))[0]
            if not a or not b:
                skipped["a state without two years"] += 1
                continue
            if a[0] > b[0] > 0 and "BC" in f.get("year_end", "") + f.get("year_start", ""):
                a = (-a[0], *a[1:])
            v = [a, b]
            if len(said) >= 2 and not {a[0], b[0]} <= said or len(said) == 1 and not said & {a[0], b[0]}:
                skipped["other years in the short description"] += 1
                continue
            v = [(y, 0, 0, c) for y, _, _, c in v]
        elif "era" in box.split():
            a, b = (one(plain(f.get(k, "")))[0] for k in ("start", "end"))
            if not a or not b:
                skipped["an age without two years"] += 1
                continue
            v = [a, b]
        else:
            v = dates(plain(f.get("date") or f.get("date_signed") or f.get("date_created") or f.get("event_date") or ""))
            v = [x for x in v if x] if v else []
            if not v:
                skipped["no date"] += 1
                continue
            # Several dates, of which not all were understood, or one that is not over
            raw = plain(f.get("date") or f.get("date_signed") or f.get("date_created") or f.get("event_date") or "")
            if {int(y) for y in re.findall(r"\b1\d{3}\b|\b20[0-2]\d\b", raw)} - {x[0] for x in v} or re.search(r"(?i)present|ongoing", raw + desc):
                skipped["more dates than one"] += 1
                continue
            if said and not {x[0] for x in v} <= said and not ({x[0] for x in v} & said and len(said) == 1):
                skipped["other years in the short description"] += 1
                continue
            text = lead(P[t])
            british = re.search(BRITISH, " ".join((desc, place(f), " ".join(part(f)))))
            if not said and not all(str(abs(x[0])) in text for x in v):
                skipped["the text does not say the year"] += 1
                continue
            if not all(told(text, x) for x in v) or any(1582 < x[0] < 1753 and british or x[0] > 1582 and re.search(r"O\.? ?S\.?|Old Style|Julian", P[t][:6000]) for x in v):
                v = [(y, 0, 0, a) for y, _, _, a in v]
        if len(v) == 2 and v[0][:3] == v[1][:3]:
            v = v[:1]
        if len(v) == 2 and v[0][:3] > v[1][:3] or v[-1][0] > 2026:
            skipped["the end before the beginning"] += 1
            continue
        rows.append(broad([n, t, "", v, place(f), sort_of(t, box, desc, part(f)), result(f), part(f), desc, "", False]))
    rows.sort(key=lambda r: -r[0])
    return rows, ask, skipped


def write(rows):
    used, out = set(), []
    fold = lambda t: re.sub(r"[^\w]+", " ", t.lower()).strip()
    for r in rows:
        used.add(fold(re.sub(r"\s*\([^)]*\)$", "", r[1])))
    keys = set()
    for n, t, names, v, where, sort, won, up, desc, note, old in rows:
        key = re.sub(r"\s*\((?!\d+ BC)[^)]*\)$", "", t)
        if key in keys:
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
        d = " to ".join(show(x) if not (old and x[2]) else f"{show(x)} old style ({show(shift(x))})" for x in v)
        out.append("\t".join((key, "|".join(names), d, where, sort, won, desc, "; ".join(up), note)))
    return out


if __name__ == "__main__":
    rows, ask, skipped = main()
    print("\n".join(ask))
    print(len(rows), "events;", dict(skipped), collections.Counter(r[5] for r in rows))
    head = "#edition\t2026-12\n#source\tWikipedia, infoboxes and short descriptions of its articles, 3 December 2026; the best known compared with a list by hand\tCC BY-SA 4.0\t2026-12-25\nkey\tnames\tEventDate:Text:event date,date of the event\tEventSite:Text:site of the event\tEventSort:Text:sort of event\tEventOutcome:Text:event outcome\tEventAbout:Text:short description of the event\tEventPart:Text:bigger event around it\tEventNote:Text:remark on the event\n"
    (HERE.parent / "src" / "events.tsv").write_text(head + "\n".join(write(rows)) + "\n", encoding="utf-8")
