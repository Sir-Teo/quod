#!/usr/bin/env python3
"""Makes src/people.tsv, src/offices.txt and src/prizes.txt out of the files that were fetched on 24 and 25 December 2026.

    build.py <folder>        then: quod-data pack src/people.tsv

items.jsonl, more.jsonl, heads.jsonl, prize.jsonl, other.jsonl: one item of Wikidata a line (CC0), from Special:EntityData
titles.tsv:    item number and name of the article, desc.tsv: item and short description, from the dumps of Wikipedia.
               Of the second only the years are looked at, to check those of Wikidata against
laureates.json, prizes.json: api.nobelprize.org, version 2.1 (CC0)
gnd.tsv:       birth and death of the best known and of those whose dates were in doubt, by the name file of the German National
               Library, d-nb.info/gnd (CC0)
cia.tsv:       CIA World Leaders (public domain), the second witness for whoever holds an office today
"""
import collections, json, pathlib, re, sys, unicodedata

D, SRC = pathlib.Path(sys.argv[1]), pathlib.Path(__file__).resolve().parent.parent / "src"
MONTHS = "January February March April May June July August September October November December".split()
LEAST = 58  # Wikipedias with an article about a dead person who is to stand in the table
JESUS = "Q302"  # also a prophet, a deity and more there
NOT_PEOPLE = {"Q22988604", "Q20643955", "Q15632617", "Q4271324", "Q95074", "Q16334295", "Q14756018", "Q24334685", "Q178885", "Q21070568", "Q3658341", "Q28020127", "Q74047"}

# Offices: positions of Wikidata, the year from which the list is complete, people who only stood in for somebody (they
# are left out), and terms put right: (name, year of the start, start, end), where start None strikes the term out.
OFFICES = {
    "president of the United States": ("Q11696", 1789, "", []),
    "vice president of the United States": ("Q11699", 1789, "", []),
    "prime minister of the United Kingdom": ("Q14211", 1721, "", [("Robert Walpole", 1721, "April 1721", "11 February 1742")]),
    # Lady Jane Grey was queen for nine days by a will and is not counted here. Mary and William were made king and queen
    # together; Stephen was a prisoner for some months and king all the same
    "monarch of England and the United Kingdom": ("Q18810062 Q110324075 Q111722535 Q9134365", 1066, "Lady Jane Grey", [
        ("Stephen, King of England", 1135, "22 December 1135", "25 October 1154"), ("Stephen, King of England", 1141, None, None), ("William III of England", 1694, "13 February 1689", "8 March 1702"), ("Mary I", 1553, "19 July 1553", "17 November 1558")]),
    "president of France": ("Q191954", 1871, "Alain Poher", []),
    "prime minister of France": ("Q1587677", 1959, "Charles de Gaulle", []),
    "chancellor of Germany": ("Q56022 Q4970706", 1949, "Walter Scheel", []),
    "president of Germany": ("Q25223", 1949, "", []),
    "pope": ("Q19546", 1592, "", []),
    "Roman emperor": ("Q842606", -27, "", []),
    "prime minister of Canada": ("Q839078", 1867, "", []),
    "prime minister of Australia": ("Q319145", 1901, "", []),
    "prime minister of New Zealand": ("Q1071117", 1935, "Hugh Watt", []),
    "prime minister of India": ("Q192711", 1947, "", []),
    # Two vice presidents and a chief justice stood in; Prasad was elected on the 24th and sworn in when the republic began
    "president of India": ("Q313383", 1950, "Mohammad Hidayatullah|B. D. Jatti", [("Rajendra Prasad", 1950, "26 January 1950", "13 May 1962"), ("V. V. Giri", 1969, "24 August 1969", "24 August 1974")]),
    "prime minister of Italy": ("Q796897", 1946, "", [("Giulio Andreotti", 1972, "17 February 1972", "7 July 1973")]),
    "president of Italy": ("Q332711", 1948, "", []),
    "prime minister of Japan": ("Q274948", 1945, "Masayoshi Ito", []),
    "emperor of Japan": ("Q208233", 1867, "", []),
    "president of Russia": ("Q218295", 1991, "Viktor Chernomyrdin", []),
    # He kept the post without its name until he died
    "leader of the Soviet Union": ("Q1048744", 1922, "Volodymyr Ivashko|Vladimir Ivashko", [("Joseph Stalin", 1922, "3 April 1922", "5 March 1953")]),
    "Taoiseach of Ireland": ("Q191827", 1937, "", []),
    "president of Ireland": ("Q213702", 1938, "", []),
    "secretary-general of the United Nations": ("Q81066", 1946, "Gladwyn Jebb|Catherine Pollard", []),
    "president of the European Commission": ("Q8882", 1958, "Manuel Marín", []),
    "president of South Africa": ("Q273884", 1994, "", []),
    "president of China": ("Q655407", 1983, "", []),
    "prime minister of Spain": ("Q844587", 1976, "Fernando de Santiago y Díaz", [("Pedro Sánchez", 2018, "2 June 2018", ""), ("Pedro Sánchez", 2020, None, None), ("Pedro Sánchez", 2023, None, None)]),
    "king of Spain": ("Q3847454", 1975, "", []),
    # The vice president acted while the president stood trial, and was sworn in when he resigned
    "president of Brazil": ("Q5176750", 1985, "", [("Fernando Collor de Mello", 1990, "15 March 1990", "29 December 1992")]),
    "president of Mexico": ("Q628004", 1934, "", []),
    "president of Argentina": ("Q12969145", 1983, "Ramón Puerta|Eduardo Camaño", []),
    "prime minister of Israel": ("Q208487", 1948, "Yigal Allon", [("Shimon Peres", 1977, None, None), ("Ehud Olmert", 2006, "14 April 2006", "31 March 2009")]),
    "president of Ukraine": ("Q579677", 1991, "Oleksandr Turchynov", []),
    "president of Poland": ("Q1054799", 1989, "", []),
    "president of Turkey": ("Q1922067", 1923, "İbrahim Şevki Atasagun|Tekin Arıburun|İhsan Sabri Çağlayangil", [("Cevdet Sunay", 1966, "28 March 1966", "28 March 1973")]),
    "chancellor of Austria": ("Q1006398", 1970, "Hartwig Löger", []),
    "president of Austria": ("Q475658", 1945, "Leopold Figl", []),
    "prime minister of the Netherlands": ("Q3058109", 1945, "", []),
    "monarch of the Netherlands": ("Q2045066", 1815, "", []),
    "king of the Belgians": ("Q13592862", 1831, "", []),
    "prime minister of Belgium": ("Q213107", 1946, "", []),
    "monarch of Sweden": ("Q1268572", 1818, "", []),
    "prime minister of Sweden": ("Q687075", 1946, "Östen Undén", []),
    "king of Norway": ("Q1294765", 1905, "", []),
    # Four weeks of another government lie between his two terms
    "prime minister of Norway": ("Q2334076", 1945, "", [("Einar Gerhardsen", 1955, "22 January 1955", "28 August 1963"), ("Einar Gerhardsen", 0, "25 September 1963", "12 October 1965")]),
    "monarch of Denmark": ("Q18341329", 1808, "", []),
    "prime minister of Denmark": ("Q795477", 1945, "", []),
    "prime minister of Portugal": ("Q1723031", 1976, "", []),
    "president of Portugal": ("Q322459", 1976, "", []),
    "president of Finland": ("Q29558", 1919, "", []),
    "president of South Korea": ("Q6296418", 1948, "Hwang Kyo-ahn", []),
    "president of Indonesia": ("Q11755916", 1945, "", []),
    "president of the Philippines": ("Q1209571", 1946, "", []),
    "president of Egypt": ("Q15618993", 1953, "Sufi Abu Taleb", []),
}
# Terms that a second list, the articles "List of ..." of the English Wikipedia, contradicts by more than a day or that leave a hole
# to the next one. Seen on 25 December 2026. Bidault led a provisional government and was no president of the republic. U Thant
# stood in from 3 November 1961 on and was appointed for good on 30 November 1962; the United Nations count from the first day.
for office, terms in {
    "prime minister of the United Kingdom": [("Stanley Baldwin", 1923, "23 May 1923", "22 January 1924")],
    "monarch of England and the United Kingdom": [("Henry VI of England", 1470, "3 October 1470", "11 April 1471")],
    "president of France": [("Georges Bidault", 1946, None, None)],
    "prime minister of France": [("Raymond Barre", 1976, "26 August 1976", "21 May 1981"), ("Édouard Balladur", 1993, "29 March 1993", "17 May 1995"), ("François Fillon", 2007, "17 May 2007", "15 May 2012"), ("Bernard Cazeneuve", 2016, "6 December 2016", "15 May 2017")],
    "chancellor of Germany": [("Konrad Adenauer", 1949, "15 September 1949", "15 October 1963")],
    "pope": [("Pope Benedict XIII", 1724, "29 May 1724", "21 February 1730")],
    "prime minister of Canada": [("Kim Campbell", 1993, "25 June 1993", "4 November 1993")],
    "prime minister of New Zealand": [("Jenny Shipley", 1997, "8 December 1997", "10 December 1999")],
    "prime minister of India": [("Atal Bihari Vajpayee", 1998, "19 March 1998", "22 May 2004")],
    "prime minister of Italy": [("Lamberto Dini", 1995, "17 January 1995", "17 May 1996")],
    "secretary-general of the United Nations": [("U Thant", 1961, "3 November 1961", "31 December 1971"), ("Ban Ki-moon", 2007, "1 January 2007", "31 December 2016")],
    "president of the European Commission": [("Sicco Mansholt", 1972, "22 March 1972", "5 January 1973")],
    "president of China": [("Yang Shangkun", 1988, "8 April 1988", "27 March 1993")],
    "president of Turkey": [("Celâl Bayar", 1950, "22 May 1950", "27 May 1960"), ("Cemal Gürsel", 1961, "26 October 1961", "28 March 1966")],
}.items():
    OFFICES[office][3].extend(terms)
# Fred Sinowatz, chancellor of Austria from 24 May 1983 to 16 June 1986, was not among the items that were fetched: his line in
# offices.txt and in people.tsv is written by hand. Fetch his item with the others next time.
YEARS_ONLY = {"Roman emperor"}
LAST = {"Roman emperor": 235}  # and the end of a list that has no end today
PRIZES = {"Q28835": "Fields Medal", "Q185667": "Turing Award", "Q188184": "Abel Prize"}
FIELDS = {"Physics": "physics", "Chemistry": "chemistry", "Physiology or Medicine": "medicine", "Literature": "literature", "Peace": "peace", "Economic Sciences": "economics"}

EAST = {"Q148", "Q29520", "Q9903", "Q8733", "Q7313", "Q7462", "Q9683", "Q7209", "Q884", "Q423", "Q28179", "Q881", "Q13426199", "Q28", "Q180573", "Q7183", "Q7204"}  # where the family name comes first
CIRCA = "Q5727902"
OFFICE = r"\b(king|queen|emperor|empress|president|minister|chancellor|ruler|pope|shah|sultan|regent|duke|monarch|sovereign|consort|politician|caliph|statesman|leader)\b"
# A title before a comma that says too little by itself
NAMES = {JESUS: "Jesus", "Q9682": "Elizabeth II", "Q129308": "King John", "Q119702": "Queen Anne", "Q182026": "King Stephen"}
HOUSE = r"House|Palace|Castle|Dacha|bunker|Hospital|Road|Street|Home|Hotel|Manor|Ch\u00e2teau|Hall|Villa\b|Lodge|Prison|Clinic|Abbey|Smriti|Mount Vernon|Clos |Hammarby|Theatre|Vernon|Fortress|Estate|Residence|Conciergerie|Tower|Palazzo|Monticello|Mill\b|The Mount|Down House|Schloss|Kremlin|Zhongnanhai|Airport|Camp\b|concentration|Hermitage|Monastery|Basilica|^\d"
towns = dict(l.rstrip("\n").split("\t") for l in open(D / "towns.tsv", encoding="utf-8")) if (D / "towns.tsv").exists() else {}
need_town = set()
report = collections.defaultdict(list)


def lines(name):
    for l in open(D / name, encoding="utf-8"):
        try:
            yield json.loads(l)
        except ValueError:
            pass


def fold(t):
    t = t.replace("ø", "o").replace("Ø", "O").replace("ł", "l").replace("Ł", "L").replace("ß", "ss").replace("æ", "ae").replace("đ", "d").replace("ı", "i")
    return "".join(c for c in unicodedata.normalize("NFD", t) if not unicodedata.combining(c)).lower().strip()


def when(x):
    """(year, month, day, Julian, precision) of a point in time; the digits are in the calendar that is stated."""
    if not isinstance(x, list) or not x:
        return None
    x = x[0] if isinstance(x[0], list) else x
    if len(x) != 3 or not isinstance(x[1], int):
        return None
    s = x[0]
    y, m, d = s[1:s.index("T")].split("-")
    y = -int(y) if s[0] == "-" else int(y)
    return (y, int(m) if x[1] > 9 else 0, int(d) if x[1] > 10 else 0, x[2] == "1985786", x[1]) if y else None


def gregorian(y, m, d):
    a = (14 - m) // 12
    j = d + (153 * (m + 12 * a - 3) + 2) // 5 + 365 * (y + 4800 - a) + (y + 4800 - a) // 4 - 32083
    a = j + 32044
    b = (4 * a + 3) // 146097
    c = a - 146097 * b // 4
    e = (4 * c + 3) // 1461
    f = c - 1461 * e // 4
    g = (5 * f + 2) // 153
    return 100 * b + e - 4800 + g // 10, g + 3 - 12 * (g // 10), f - (153 * g + 2) // 5 + 1


def plain(y, m=0, d=0):
    return (f"{d} " if d else "") + (MONTHS[m - 1] + " " if m else "") + (f"{-y} BC" if y < 0 else str(y))


def show(w):
    y, m, d, old, precision = w
    if old and d and (y, m, d) > (1582, 10, 4):
        return f"{plain(y, m, d)} old style ({plain(*gregorian(y, m, d))})"
    return plain(y, m, d)


# Where two witnesses speak against Wikidata, or its day is too exact: only the baptism of Beethoven is known, on the 17th;
# the birth of Fermat in 1601 was that of a brother who died
PUT_RIGHT = {("Q75655", "P569"): "about 1607", ("Q255", "P569"): "December 1770", ("Q102822", "P570"): "1 March 1911", ("Q160499", "P570"): "17 May 1838", ("Q153248", "P569"): "4 April 1914",
             ("Q12306", "P569"): "7 January 1800", ("Q312976", "P569"): "about 1511"}


def date(r, p, second):
    """The date as the table has it, with "about" if the sources say so or do not agree; "" if it is not known well enough."""
    if (r["q"], p) in PUT_RIGHT:
        return PUT_RIGHT[r["q"], p]
    v = [x for x in r["c"].get(p, []) if x["r"] != "d"]
    # Two witnesses against one: the article and the library have the same year, and Wikidata has it nowhere
    library = [t for t in gnd.get(r["q"], ({}, {}))[p == "P570"] if second and t[0] in second]
    if library and not any(when(x["v"]) and when(x["v"])[0] in second for x in v):
        report["outvoted"].append(f"{r['l']} {p} {library}")
        return plain(*library[0])
    v = [x for x in v if x["r"] == "p"] or v
    v = [(w, CIRCA in str(x.get("q", {}).get("P1480", ""))) for x in v if (w := when(x["v"]))]
    if not v:
        return ""
    if second and re.search(OFFICE, seconds.get(r["q"], ""), re.I) and min(abs(y - x[0][0]) for y in second for x in v) > 11:
        report["the article tells the years of an office"].append(r["l"])
        second = None
    # Of several dates the ones count that the German National Library or the article agrees with
    third = gnd.get(r["q"], ({}, {}))[p == "P570"]
    same = [x for x in v if x[0][:3] in third or x[0][3] and x[0][2] and gregorian(*x[0][:3]) in third]
    if third and not same and v[0][0][2] and all(t[2] for t in third):
        report["another day in the German National Library"].append(f"{r['l']} {p} {sorted(x[0][:3] for x in v)} {sorted(third)}")
    if same and any(x[0][2] for x in same) and not any(x[1] for x in same):
        report["days seen in the German National Library"].append(r["l"])
        v, second = same, None
    v = [x for x in v if second and x[0][0] in second and x[0][4] > 8] or v
    v.sort(key=lambda x: -x[0][4])
    (w, circa), years = v[0], {x[0][0] for x in v}
    if w[4] < 8:
        return ""
    if w[4] == 8 or len(years) > 1:
        circa = True
    if second and w[0] not in second:
        near = min(second, key=lambda y: abs(y - w[0]))
        # In the last centuries years are known, so one of the two is a mistake
        if abs(near - w[0]) > (2 if w[0] > 1700 else 25):
            report["years do not agree, left out"].append(f"{r['l']} {p} {w[0]} {sorted(second)}")
            return ""
        if abs(near - w[0]) > 1 or w[1] not in (1, 12):
            report["years do not agree, about"].append(f"{r['l']} {p} {w[0]} {sorted(second)}")
            circa = True
    if circa:
        return "about " + plain(w[0])
    # Two days in one year: the month if it is the same, or the year
    days = {gregorian(*x[0][:3]) if x[0][3] and x[0][0] > 1582 else x[0][:3] for x in v if x[0][4] == 11}
    if len(days) > 1:
        return plain(w[0], w[1] if len({x[1] for x in days}) == 1 else 0)
    return show(w)


def german(t):
    """1867-11-07 or 1867, as the German National Library writes it."""
    return {tuple(int(x) for x in d.split("-")) + (0,) * (2 - d.count("-")) for d in t.split("|") if re.fullmatch(r"\d{4}(-\d\d){0,2}", d)}


gnd = {}
if (D / "gnd.tsv").exists():
    for l in open(D / "gnd.tsv", encoding="utf-8"):
        q, _, a, b, *_ = l.split("\t")
        gnd[q] = german(a), german(b)
items = {}
for f in ("other.jsonl", "prize.jsonl", "items.jsonl", "more.jsonl", "heads.jsonl"):
    for r in lines(f):
        r["l"] = r.get("l") or r.get("mul") or r.get("t") or ""
        items[r["q"]] = r
titles = {}
need = {x["v"] for r in items.values() for p in ("P19", "P20", "P106") for x in r["c"].get(p, []) if isinstance(x["v"], str)}
for l in open(D / "titles.tsv", encoding="utf-8"):
    q, t = l.rstrip("\n").split("\t", 1)
    if "Q" + q in need:
        titles["Q" + q] = t.replace("\\'", "'").replace('\\"', '"')
seconds = {}
for l in open(D / "desc.tsv", encoding="utf-8"):
    q, d = l.rstrip("\n").split("\t", 1)
    if q in items:
        seconds[q] = d


def second_years(q):
    """Years of birth and death in the short description of the article: "Italian painter (1452-1519)"."""
    t = seconds.get(q, "")
    m = re.search(r"\((?:c\. ?|born |b\. |d\. |died )?(\d{1,4})(?:/\d+)?( BCE?| AD| CE)?(?: ?[\u2013-] ?(?:c\. ?)?(\d{1,4})( BCE?| AD| CE)?)?\)", t)
    if not m or re.search(r"\((d\.|died|r\.|fl)", t):
        return None, None
    a, x, b, y = m.groups()
    if b and not x and not y and int(a) > 100 > int(b):  # 1806-08: an office
        return None, None
    late = bool(y and "BC" in y) or bool(x and "BC" in x and not b)
    first = bool(x and "BC" in x) or bool(y and "BC" in y)
    return {-int(a) if first else int(a)}, ({-int(b) if late else int(b)} if b else None)


def human(r):
    kinds = {x["v"] for x in r["c"].get("P31", [])}
    return "Q5" in kinds and (not kinds & NOT_PEOPLE or r["q"] == JESUS)


def where(q):
    """The place, and for a house or a hospital the town in which it stands."""
    t = titles[q]
    if re.search(HOUSE, t):
        (need_town if q not in towns else set()).add(q)
        town = towns.get(q)
        return f"{bare(t)}, {bare(town)}" if town and bare(town) not in t else bare(t)
    return "Washington, D.C." if t == "Washington, D.C." else bare(t)


def bare(t):
    return re.sub(r" \(.*\)$", "", t).split(",")[0].strip()


laureates = json.load(open(D / "laureates.json"))
laureates = laureates if isinstance(laureates, list) else laureates["laureates"]
nobel = {x["wikidata"]["id"]: x for x in laureates}

# ---------- names: the title of the article, and what tells two people of one name apart ----------
key, taken = {}, {}


def peer(r):
    """Henry John Temple, 3rd Viscount Palmerston, is Lord Palmerston, and Arthur Wellesley the Duke of Wellington."""
    m = re.search(r", (?:1?\d(?:st|nd|rd|th)) (Duke|Marquess|Earl|Viscount|Baron) (of )?([A-Z][^,()]+)$", r.get("t") or r["l"])
    return m and (f"Duke of {m[3]}" if m[1] == "Duke" else f"Earl {m[3]}" if m[1] == "Earl" and not m[2] else f"Lord {m[3]}")


def name(q):
    """The key of a person: the more famous one of two gets the bare name."""
    if q in key:
        return key[q]
    r = items[q]
    k = NAMES.get(q) or peer(r) or bare(r.get("t") or "") or bare(r["l"])
    if k in taken:
        other = re.search(r" \((.*)\)$", r.get("t") or "")
        b = when(next((x["v"] for x in r["c"].get("P569", [])), None))
        k = f"{k} the {other[1]}" if other and re.fullmatch("[a-z ]+", other[1]) else f"{k} born {b[0]}" if b else f"{k} {q}"
    key[q], taken[k] = k, q
    return k


by_fame = sorted((r for r in items.values() if human(r)), key=lambda r: (-r["n"], int(r["q"][1:])))
for r in by_fame:
    name(r["q"])

# ---------- offices ----------
terms, holders = [], set()


def number(w):
    return (w[0] + (w[0] < 0)) * 365.25 + (w[1] or 7) * 30.44 + (w[2] or 15)


def roster(office):
    ids, since, acting, repairs = OFFICES[office]
    acting, met, v = set(filter(None, acting.split("|"))), set(), []
    for r in by_fame:
        for x in r["c"].get("P39", []):
            q = x.get("q", {})
            s, e = when(q.get("P580")), when(q.get("P582"))
            if x["v"] in ids.split() and s and since <= s[0] <= LAST.get(office, 2026):
                v.append([s, e, r["q"]])
    v.sort(key=lambda x: (number(x[0]), number(x[1]) if x[1] else 1e9))
    out = []
    for s, e, q in v:
        if name(q) in acting or items[q]["l"] in acting:
            met |= {name(q), items[q]["l"]}
            continue
        last = next((x for x in reversed(out) if x[2] == q), None)
        # A second mandate that follows the first is one stay in office; a rougher statement of the same term is dropped
        if last and last[1] and (abs(number(last[1]) - number(s)) < 40 or number(s) < number(last[1])):
            if not e or number(e) > number(last[1]) and e[4] > 9:
                last[1] = e
        elif last and not last[1]:
            continue
        else:
            out.append([s, e, q])
    report["stood in, but not in the data"] += [f"{office}: {x}" for x in acting - met]
    done = []
    for s, e, q in out:
        if office in YEARS_ONLY:
            s, e = (s[0], 0, 0, False, 9), e and (e[0], 0, 0, False, 9)
        done.append([plain(*s[:3]), plain(*e[:3]) if e else "", q, s[0]])
    for who, year, s, e in repairs:
        hit = [t for t in done if who in (name(t[2]), items[t[2]]["l"]) and (t[3] == year or not year)]
        if not hit:
            report["repairs without a term"].append((office, who, year, [(name(t[2]), t[3]) for t in done if abs(t[3] - year) < 20]))
            continue
        if not year:
            done.insert(done.index(hit[-1]) + 1, [s, e, hit[-1][2], 0])
        elif s is None:
            done.remove(hit[-1])
        else:
            hit[-1][:2] = s, e
    return done


open_end = []
for office in OFFICES:
    v = roster(office)
    for s, e, q, _ in v:
        terms.append((office, name(q), s, e))
        holders.add(q)
    now = [name(q) for s, e, q, _ in v if not e]
    if office not in LAST:
        open_end.append((office, now))
        assert len(now) <= 1, (office, now)

# ---------- prizes ----------
prizes = []
for p in json.load(open(D / "prizes.json")) if isinstance(json.load(open(D / "prizes.json")), list) else json.load(open(D / "prizes.json"))["nobelPrizes"]:
    field = FIELDS[p["category"]["en"]]
    if not p.get("laureates"):
        prizes.append((f"Nobel {field}", p["awardYear"], "", "", ""))
    for l in p.get("laureates", []):
        x = next(x for x in laureates if x["id"] == l["id"])
        q = x["wikidata"]["id"]
        person = "orgName" not in x
        who = name(q) if person and q in items and human(items[q]) else (x.get("knownName") or x["orgName"])["en"]
        why = re.sub(r"\s+", " ", re.sub(r"<[^>]+>", "", l.get("motivation", {}).get("en", ""))).strip().strip('"')
        prizes.append((f"Nobel {field}", p["awardYear"], ("" if person else "=") + who, l["portion"] + ("" if (x.get("gender") or "") != "female" else " f"), why))
        if person:
            holders.add(q)
for r in by_fame:
    for x in r["c"].get("P166", []):
        t = when(x.get("q", {}).get("P585"))
        if x["v"] in PRIZES and x["r"] != "d":
            holders.add(r["q"])
            prizes.append((PRIZES[x["v"]], str(t[0]) if t else "?", name(r["q"]), "", ""))
for q, year in ("Q4756294", 2024), ("Q92931", 2025):  # Barto and Bennett: Wikidata has the award only for those they share it with
    prizes.append(("Turing Award", str(year), name(q), "", ""))
    holders.add(q)
prizes = sorted(set(prizes))

# ---------- people ----------
rows = []
for r in by_fame:
    q = r["q"]
    a, b = second_years(q)
    if q in nobel:
        n = nobel[q]
        a = {int(n["birth"]["year"])} if n.get("birth", {}).get("year") else a
        b = {int(n["death"]["year"])} if n.get("death", {}).get("year") else b
        # Where the article and the foundation agree against Wikidata, their day counts; another day in the same year makes two
        for p, k in ("P569", "birth"), ("P570", "death"):
            t, y = n.get(k, {}).get("date") or "", n.get(k, {}).get("year")
            w = next((when(x["v"]) for x in r["c"].get(p, [])), None)
            if not y or not re.fullmatch(r"\d{4}-\d\d-\d\d", t) or "-00" in t:
                continue
            own = {"r": "p", "v": [f"+{t}T00:00:00Z", 11, "1985727"]}
            if not w or w[0] != int(y) and int(y) in (second_years(q)[p == "P570"] or ()):
                report["laureates by the Nobel foundation"].append(f"{name(q)} {p} {w and w[:3]} {t}")
                r["c"][p] = [own]
            elif w[0] == int(y) and w[4] == 11 and tuple(map(int, t.split("-"))) != (gregorian(*w[:3]) if w[3] else w[:3]):
                report["another day in the Nobel list"].append(f"{name(q)} {p} {w[:3]} {t}")
                r["c"][p] = [{"r": "p", "v": x["v"]} for x in r["c"][p]] + [own]
    born, died = date(r, "P569", a), date(r, "P570", b)
    dead = bool(r["c"].get("P570")) or bool(b) or any(when(x["v"]) and when(x["v"])[0] < 1906 for x in r["c"].get("P569", []))
    if not dead and q not in holders or dead and r["n"] < LEAST and q not in holders:
        continue
    if q not in seconds and q not in nobel:
        report["nothing to compare the years with"].append(name(q))
    place = lambda p: next((where(x["v"]) for x in r["c"].get(p, []) if x["v"] in titles), "") if dead else ""
    jobs = [bare(titles[x["v"]]).lower() for x in r["c"].get("P106", []) if x["v"] in titles][:5] if dead else []
    about = re.sub(r"\s*\((?=[^)]*\d)[^)]*\)", "", r.get("d") or "").strip().rstrip(".") if dead else ""
    # A description that tells years or a reign may be at odds with the columns, so those words go
    about = re.sub(r",? (from|between|since|in) [^,;]*\d{2,4}[^,;]*", "", about) if re.search(r"\d", about) else about
    if re.search(r"\d{3}", about) or re.search(r"serial killer|pornograph", about, re.I):
        about = ""
    # A bare year before Christ is what later writers worked out
    born, died = (f"about {t}" if t and re.fullmatch(r"\d+ BC", t) else t for t in (born, died))
    about = about.replace("Greman", "German")
    if born and died and "BC" not in born and int(re.findall(r"\d+", died)[-1]) - int(re.findall(r"\d+", born)[-1]) > 122:
        report["too old to believe, birth left out"].append(f"{name(q)} {born} {died}")
        born = ""
    rows.append([q, name(q), born, died, place("P19"), place("P20"), ", ".join(dict.fromkeys(jobs)), about.replace("\t", " ")])

# Names under which somebody is known too. A family name alone stands for whoever is clearly the best known
fame = {q: items[q]["n"] for q, *_ in rows}
claims, order = collections.defaultdict(dict), {}
initials = lambda t: re.sub(r"\b([A-Z])\. ?(?=[A-Z]\.)", r"\1", t).replace(".", "")
for q, k, *_ in rows:
    r = items[q]
    last = fold(k.split()[-1])
    v = [r["l"], bare(r["l"]), bare(r.get("t") or "")]
    # Of the other names those with the family name in them, and no single letter for the first name
    more = [t for t in r.get("a", []) if last in fold(t).split() and not re.match(r"[A-Z]\.? \S+$", t)] if " " in k else r.get("a", [])
    v += sorted(more, key=len)
    v += [initials(t) for t in v + [k] if "." in t] + [t.replace(".", "") for t in v + [k] if "." in t]
    if peer(r):
        v = [bare(r.get("t") or r["l"])] + v
    if re.search(r" (I|II|III|IV|V|VI|VII|VIII|XIV|XVI) of ", r["l"]):
        v.insert(0, re.sub(r" of .*", "", r["l"]))
    order[q] = {fold(t): i for i, t in reversed(list(enumerate(v)))}
    for t in v:
        t = t.strip()
        if 2 < len(t) < 40 and " " in t and fold(t) != fold(k) and re.fullmatch(r"[A-Za-zÀ-žḀ-ỿ' .\u2019-]+", t):
            claims[fold(t)].setdefault(q, 0.75)
    w = k.split()
    family = re.fullmatch(r"[A-ZÀ-Ž][\w'\u2019-]{2,}", w[-1]) and not re.search(r"\b(of|the|king|queen|emperor|pope|saint)\b|\b[IVX]+$", k, re.I)
    if len(w) > 1 and family and not EAST & {x["v"] for x in r["c"].get("P27", [])}:
        claims[fold(w[-1])].setdefault(q, 0.0)
        for small in ("van", "von", "de", "da", "del", "le", "la", "di"):
            if small in [x.lower() for x in w[1:-1]]:
                at = [x.lower() for x in w].index(small)
                claims[fold(" ".join(w[at:]))].setdefault(q, 0.6)
    elif len(w) == 1 and len(r["l"].split()) > 1:
        claims[fold(r["l"].split()[-1])].setdefault(q, 0.0) if not re.search(r" of |[IVX]+$", r["l"]) else None
full = {fold(k): q for q, k, *_ in rows}
# Family names that are words, first names, places or only the end of a name: nobody means the person by them alone
ALONE = set("""abe abel affan ahmed al-khattab amin annan antoinette antony arthur asturias aurelius bellen berry bolivar born braille brown buck bull burnham burns
    cash charles cleveland collins cook dalton david day dean diesel douglas duncan eden emerson france francis franck frank franklin gama
    gaulle george grant grass gray green guillaume guin gul gustaf harper harris harrison harvey hillary hoff houston jahan james kan
    khan klerk laden lama lawrence lee lewis leyen london love madison may mayer mercury michael mill miller mitchell moore more morse munch munro nelson onnes orange
    paris parks peck pei philip pot pound rand ray rhodes ross sand santos scott sen shankar silva simon singer singh smith spencer stark stern swift talib taylor
    temple teresa theresa thomson turner tyler vance vega waals walker wallace watson wayne wells white williams wilson wright wulff young""".split())
extra = collections.defaultdict(list)
for t, who in claims.items():
    v = sorted(who, key=lambda q: -fame[q])
    if t in full and full[t] not in who and " " not in t:
        continue
    if t in full:
        continue
    if " " not in t:
        if t in ALONE or fame[v[0]] < 85:
            continue
        v = [q for q in v if fame[q] >= 0.7 * fame[v[0]]][:4]
    else:
        v = v[:1]
    for q in v:
        extra[q].append(t)
SHORT = {"Mao Zedong": "mao, chairman mao", "Galileo Galilei": "galileo", "Dante Alighieri": "dante", "Rembrandt": "rembrandt van rijn", "Raphael": "raffaello", "Queen Victoria": "victoria", "King John": "john of england, king john of england", "Queen Anne": "anne of great britain", "Julius Caesar": "gaius julius caesar", "George H. W. Bush": "george bush senior, bush senior", "Xi Jinping": "xi",
         "John F. Kennedy": "jfk", "Franklin D. Roosevelt": "fdr", "Martin Luther King Jr.": "martin luther king, mlk", "Mahatma Gandhi": "gandhi", "Elizabeth II": "queen elizabeth, queen elizabeth ii, the queen of england",
         "Charles III": "king charles, king charles iii", "Barack Obama": "obama", "Donald Trump": "trump", "Leonardo da Vinci": "leonardo", "Jesus": "jesus christ, jesus of nazareth", "The Buddha": "buddha, gautama buddha",
         "Genghis Khan": "chinggis khan", "Mother Teresa": "saint teresa of calcutta", "Diana": "lady di, princess diana, lady diana", "Alexander the Great": "alexander iii of macedon", "Muhammad": "the prophet muhammad, mohammed"}
for q, k, *_ in rows:
    extra[q] += [t for t in SHORT.get(k, "").split(", ") if t and t not in full and t not in extra[q]]
with open(SRC / "people.tsv", "w", encoding="utf-8") as f:
    f.write("#edition\t2026-12\n#source\tWikidata\tCC0 1.0\t2026-12-25\n")
    f.write("key\tnames\tBirthDate:Text:birth date,date of birth,birthday,birthdate\tDeathDate:Text:death date,date of death,day of death\tBirthPlace:Text:birthplace,place of birth,birth place\tDeathPlace:Text:place of death,death place\tProfession:Text:profession,occupation,job\tDescription:Text:description,short description\n")
    for q, k, born, died, a, b, jobs, about in rows:
        v = sorted(dict.fromkeys(extra[q]), key=lambda t: (t not in SHORT.get(k, "").split(", "), " " in t, order[q].get(t, 99)))[:4 if k in SHORT else 2]
        f.write("\t".join([k, "|".join(v), born, died, a, b, jobs, about]) + "\n")
known = {k for _, k, *_ in rows}
assert {p[2] for p in prizes if p[2] and p[2][0] != "="} | {t[1] for t in terms} <= known, sorted({p[2] for p in prizes if p[2] and p[2][0] != "="} | {t[1] for t in terms} - known)[:9]
MONTH = "January February March April May June July August September October November December".split()
place_of = {o: n for n, o in enumerate(dict.fromkeys(t[0] for t in terms))}
def begin(t):
    w = t[2].removeprefix("about ").split(" old style")[0].split()
    if w[-1] == "BC":
        return place_of[t[0]], -int(w[-2]), 0, 0
    return place_of[t[0]], int(w[-1]), MONTH.index(w[-2]) if len(w) > 1 else 0, int(w[-3]) if len(w) > 2 else 0
terms.sort(key=begin)
(SRC / "offices.txt").write_text("".join("\t".join(t) + "\n" for t in terms), encoding="utf-8")
(SRC / "prizes.txt").write_text("".join("\t".join(p) + "\n" for p in prizes), encoding="utf-8")

print(len(rows), "people,", sum(not r[3] for r in rows), "without a day of death,", sum(not r[2] for r in rows), "without one of birth,", len(terms), "terms,", len(prizes), "prizes")
print(collections.Counter(p[0] for p in prizes), "without a year:", [p for p in prizes if p[1] == "?"])
cia = {}
for l in open(D / "cia.tsv", encoding="utf-8"):
    c, t = l.rstrip("\n").split("\t", 1)
    cia[c] = t.split("|")
(D / "ids_towns.txt").write_text("\n".join(sorted(need_town)))
print(len(need_town), "houses without a town; keys cut at a comma:", [k for q, k, *_ in rows if " " not in k and "," in (items[q].get("t") or items[q]["l"])])
print("family names alone:", " ".join(t for t, v in sorted(claims.items()) if " " not in t and any(t in extra[q] for q in v)))
print("in office today:")
for office, now in open_end:
    land = re.sub(r"^.* of (the )?", "", office).replace("Belgians", "Belgium").replace("South Korea", "Korea, South").replace("Turkey", "Turkey")
    t = next((v for c, v in cia.items() if land.lower() in c.lower()), [])
    last = fold(now[0].split()[-1]) if now else "?"
    hit = [(t[k - 1], t[k]) for k in range(1, len(t)) if last in fold(t[k])][:1]
    print("  ", "ok " if hit else "???", office, now, hit, t[2:3])
for k, v in report.items():
    print(k, len(v), v[:60])
