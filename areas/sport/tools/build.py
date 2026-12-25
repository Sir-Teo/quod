#!/usr/bin/env python3
"""Makes src/champions.txt, src/medals.txt, src/records.txt and src/matches.txt out of files that were fetched on 25 December 2026.

    build.py <folder>

wp/*.html:                                   articles of the English Wikipedia (CC BY-SA 4.0), named as the article with _ for a blank.
                                             Only years, names, scores, marks and counts are taken, and no sentence
results.csv, shootouts.csv, goalscorers.csv: github.com/martj42/international_results (CC0 1.0), men's full internationals

What a page says twice is compared: medals with the line "Totals" and with the table of all games, champions with the count
of titles, finals of the World Cup with the list of matches. Whatever does not agree is printed.
"""
import collections, csv, html, pathlib, re, sys

D, SRC = pathlib.Path(sys.argv[1]), pathlib.Path(__file__).resolve().parent.parent / "src"
TAG = r"""<(?:[^>"']|"[^"]*"|'[^']*')*>"""


def cell(s):
    s = re.sub(r"<sup.*?</sup>|<style.*?</style>|<span[^>]*display:\s*none[^>]*>.*?</span>", "", s, flags=re.S)
    s = re.sub(r"</li>", " ; ", re.sub(r"<br\s*/?>", " / ", s))
    return re.sub(r"\s+", " ", html.unescape(re.sub(TAG, "", s))).replace("\u200e", "").replace("\xad", "").strip()


def tables(title):
    """Heading and rows of every table of an article, cells that reach over several rows or columns repeated."""
    t = (D / "wp" / (title.replace("/", "_").replace(" ", "_") + ".html")).read_text(encoding="utf-8")
    t = re.sub(r""" (?:data-mw|about|typeof|data-parsoid)=(?:"[^"]*"|'[^']*')""", "", t)
    out = []
    for m in re.finditer(r'<table[^>]*class="[^"]*wikitable[^"]*"[^>]*>(.*?)</table>', t, re.S):
        h = re.findall(r"<h[234][^>]*>(.*?)</h[234]>", t[:m.start()], re.S)
        rows, span = [], {}
        for r in re.findall(r"<tr[^>]*>(.*?)</tr>", m[1], re.S):
            row, c = [], 0

            def held():
                nonlocal c
                while span.get(c, [0])[0] > 0:
                    row.append(span[c][1])
                    span[c][0] -= 1
                    c += 1

            for a, b in re.findall(r"<t[hd]([^>]*)>(.*?)(?=<t[hd][ >]|$)", r, re.S):
                held()
                down, wide = (int((re.search(k + r'="?(\d+)', a) or [0, 1])[1]) for k in ("rowspan", "colspan"))
                v = cell(b)
                for _ in range(min(wide, 12)):
                    row.append(v)
                    if down > 1:
                        span[c] = [down - 1, v]
                    c += 1
            held()
            rows.append(row)
        out.append((cell(h[-1]) if h else "", rows))
    return out


def clean(t):
    """`Rod Laver (3/4) *`, `Green Bay Packers / (1, 1–0)`, `/ Uruguay` as the name alone."""
    t = re.sub(r"\s*\((?:[\dC]|EC|WC|NHL|PCHA|WHL|NHA|C\)|A\)).*$", "", t)
    return re.sub(r"[\s*†‡§#^◊]+$", "", t.strip(" /")).strip()


def score(t):
    return re.sub(r"\s*\(?(a\.e\.t\.|g\.g\.|asdet)\)?|\s*\(scorecard\)", "", t).replace("–", "-").replace("−", "-").strip()


def year(t):
    """The year in which a season ended: 1955–56, 1999–2000."""
    m = re.match(r"(\d{2})(\d{2})(?:[–-](\d{4}|\d{2})(?!\d))?", t)
    return t[:4] if not m[3] else m[3] if len(m[3]) == 4 else str(int(m[1]) + (m[3] < m[2])) + m[3]


# ---------- champions: a head "= key | names | what is won | words for the other one" and a line for each year ----------
SERIES = []


def series(key, names, what, rows):
    v = [[re.sub(r"\s+", " ", x).strip() for x in r] for r in rows if r[0] <= "2026"]
    # A final that was played again, and a champion who changed the car in the middle of the year, are one line
    for a, b in zip(v, v[1:]):
        if a[:2] == b[:2] and key != "Copa América" and key != "Australian Open, men":
            b[2] = f"{a[2]}, then {b[2]}" if key != "Formula One" else f"{a[2]} and {b[2]}"
            a[1] = ""
        elif a[:2] == b[:2]:
            b[2], a[1] = f"{a[2]}, {b[2]}", ""
    v = [r for r in v if r[1]]
    v.sort(key=lambda r: r[0])
    twice = [y for y, n in collections.Counter(r[0] for r in v).items() if n > 1]
    print(f"{key}: {len(v)}, {v[0][0]} to {v[-1][0]}, {collections.Counter(r[1] for r in v).most_common(3)}", "twice " + " ".join(twice) if twice else "")
    for pair in filter(None, SAME.get(key, "").split("|")):
        assert any(r[1] == pair.split("=")[0] for r in v), (key, pair)
    SERIES.append(f"= {key}\t{names}\t{what}\t{SAME.get(key, '')}\n" + "".join("\t".join(r).rstrip("\t") + "\n" for r in v))


def rows(title, near, head, cols, least=4):
    """The columns `cols` of all tables under a heading like `near` whose head has the words `head`."""
    some = False
    for h, t in tables(title):
        k = next((k for k in (0, 1) if len(t) > max(least, k) and all(any(re.fullmatch(w, c) for c in t[k]) for w in head)), None)
        if k is None or not re.search(near, h):
            continue
        for r in t[k + 1:]:
            if len(r) > max(cols) and re.match(r"\d{4}", r[cols[0]]):
                some = True
                yield [r[c] for c in cols]
    assert some, title


# A country, a club or a player under another name, which counts as the same: FIFA and UEFA count so, and the lists of the
# tournaments. Franchises that moved keep their titles, as their leagues say.
SAME = {
    "World Cup|European Championship": "West Germany=Germany",
    "Africa Cup of Nations": "United Arab Republic=Egypt|Congo-Kinshasa=DR Congo|Zaire=DR Congo|PR Congo=Congo",
    "Asian Cup": "",
    "La Liga": "Madrid FC=Real Madrid|Atlético Aviación=Atlético Madrid",
    "Serie A": "Ambrosiana-Inter=Internazionale",
    "Super Bowl": "Baltimore Colts=Indianapolis Colts|Oakland Raiders=Las Vegas Raiders|Los Angeles Raiders=Las Vegas Raiders|St. Louis Rams=Los Angeles Rams|Washington Redskins=Washington Commanders",
    "NBA Finals": "Minneapolis Lakers=Los Angeles Lakers|Philadelphia Warriors=Golden State Warriors|Rochester Royals=Sacramento Kings|Syracuse Nationals=Philadelphia 76ers|St. Louis Hawks=Atlanta Hawks|Washington Bullets=Washington Wizards|Seattle SuperSonics=Oklahoma City Thunder",
    "World Series": "Boston Americans=Boston Red Sox|New York Giants=San Francisco Giants|Philadelphia Athletics=Athletics|Oakland Athletics=Athletics|Boston Braves=Atlanta Braves|Milwaukee Braves=Atlanta Braves|Brooklyn Dodgers=Los Angeles Dodgers|Washington Senators=Minnesota Twins|Cleveland Indians=Cleveland Guardians",
    "Stanley Cup": "Chicago Black Hawks=Chicago Blackhawks|Toronto Hockey Club=Toronto Maple Leafs|Toronto St. Patricks=Toronto Maple Leafs",
    "Wimbledon, women": "Helen Moody=Helen Wills|Dorothea Lambert Chambers=Dorothea Douglass|Blanche Hillyard=Blanche Bingley|Charlotte Sterry=Charlotte Cooper|Margaret Smith=Margaret Court|Kitty Godfree=Kitty McKane",
    "US Open, women": "Molla Mallory=Molla Bjurstedt|Margaret Smith=Margaret Court|Margaret Osborne=Margaret Osborne duPont",
    "French Open, women": "Helen Wills Moody=Helen Wills",
    "Australian Open, women": "Margaret Smith=Margaret Court",
}
SAME = {k: v for ks, v in SAME.items() for k in ks.split("|")}
HOSTS = {  # who was host, where the table names the town of the final only
    "World Cup": "1930 Uruguay|1934 Italy|1938 France|1950 Brazil|1954 Switzerland|1958 Sweden|1962 Chile|1966 England|1970 Mexico|1974 West Germany|1978 Argentina|1982 Spain|1986 Mexico|1990 Italy|1994 United States|1998 France|2002 South Korea and Japan|2006 Germany|2010 South Africa|2014 Brazil|2018 Russia|2022 Qatar|2026 Canada, Mexico and the United States",
    "European Championship": "1960 France|1964 Spain|1968 Italy|1972 Belgium|1976 Yugoslavia|1980 Italy|1984 France|1988 West Germany|1992 Sweden|1996 England|2000 Belgium and the Netherlands|2004 Portugal|2008 Austria and Switzerland|2012 Poland and Ukraine|2016 France|2020 eleven countries of Europe, played in 2021|2024 Germany",
}
HOSTS = {k: dict((x[:4], x[5:]) for x in v.split("|")) for k, v in HOSTS.items()}


def score(t):
    """`2–1 (a.e.t.)`, `3–3*` as `2-1 after extra time`, `3-3, won on penalties`."""
    more = " after extra time" if re.search(r"a\.e\.t|†", t) else ", won on penalties" if re.search(r"\*|\bp\b|pen|\(\d+–\d+", t) else ""
    m = re.search(r"\d+–\d+", t)
    return m[0].replace("–", "-") + more if m else ""


def host(t):
    v = [x.strip() for x in re.sub(r"(?<=[a-z]) (?=[A-Z])", "\n", t.replace(";", "\n").replace("/", "\n").replace("Sri Lanka", "SriLanka").replace("South ", "South_").replace("New Zealand", "New_Zealand").replace("United States", "United_States").replace("United Arab Emirates", "United_Arab_Emirates").replace("Saudi Arabia", "Saudi_Arabia").replace("Burkina Faso", "Burkina_Faso").replace("Ivory Coast", "Ivory_Coast").replace("Equatorial Guinea", "Equatorial_Guinea").replace("El Salvador", "El_Salvador").replace("Costa Rica", "Costa_Rica").replace("Hong Kong", "Hong_Kong").replace("Arab Republic", "Arab_Republic").replace("United Arab", "United_Arab").replace("Home-and-away basis", "home and away")).split("\n")]
    v = [x.replace("_", " ").replace("SriLanka", "Sri Lanka") for x in v if x]
    v = list(dict.fromkeys(v))
    return v[0] if len(v) == 1 else ", ".join(v[:-1]) + " and " + v[-1] if v else ""


def name(t):
    """`Rod Laver (3/4) *`, `Green Bay Packers / (1, 1–0)`, `/ Uruguay` as the name alone."""
    t = re.sub(r"\s*/?\s*\((?=[\dCANEWPU]).*$", "", t.strip(" /"))
    return re.sub(r"[\s*†‡§#^◊]+$", "", t).strip()


def played(v):
    return [r for r in v if r[1] and not re.match(r"(TBD|TBA|Cancel|Not held|No (champion|competition|tourn|Tour)|Suspended|Tournament|World War|Tour|Not played|Vacant|None|not held|—|–|Competition|No winner|Championship|Season cancel)", r[1])]


def champions():
    pages = lambda t, near, head, cols: [r[:1] + [name(r[1])] + r[2:] for r in rows(t, near, head, cols)]
    cup = lambda key, t: [[y, w, score(s), name(o), HOSTS[key][y]] for y, w, s, o in rows(t, "List of", ["Year", "Winners", "Score", "Runners-up"], [0, 1, 2, 3]) if w and y in HOSTS[key]]
    series("World Cup", "fifa world cup|football world cup|soccer world cup|men's world cup|mens world cup|world cup in football|world cup of football|fifa men's world cup", "the football World Cup of men", cup("World Cup", "List of FIFA World Cup finals"))
    a = [[y, name(w), score(s), name(o), host(h)] for y, h, w, s, o in rows("FIFA Women's World Cup", "Results", ["Champions", "Score"], [1, 2, 3, 4, 5]) if w]
    series("Women's World Cup", "womens world cup|women world cup|fifa women's world cup|fifa womens world cup|women's football world cup|women's soccer world cup", "the football World Cup of women", played(a))
    series("European Championship", "euro|euros|the euros|uefa euro|european football championship|european cup of nations|uefa european championship|euro cup|european championships", "the European football championship of men", cup("European Championship", "List of UEFA European Championship finals"))
    a = [[y, name(w), score(s), name(o), host(h)] for y, h, w, s, o in rows("Copa América", "Results", ["Champion", "Runner-up"], [1, 2, 3, 4, 5])]
    series("Copa América", "copa america|south american championship|copa", "the football championship of South America", played(a))
    a = [[y, name(w), score(s), name(o), host(h)] for y, h, w, s, o in rows("Africa Cup of Nations", "Results", ["Champions", "Runners-up"], [1, 2, 4, 5, 6])]
    series("Africa Cup of Nations", "african cup of nations|afcon|africa cup|african cup|can", "the football championship of Africa", played(a))
    a = [[y, name(w), score(s), name(o), host(h)] for y, h, w, s, o in rows("AFC Asian Cup", "Results", ["Champions", "Runners-up"], [1, 2, 3, 4, 5])]
    series("Asian Cup", "afc asian cup|asia cup of football|asian football championship", "the football championship of Asia", played(a))
    a = [[y, name(w), score(s), name(o), host(h)] for y, h, w, s, o in rows("CONCACAF Gold Cup", "Results", ["Champions", "Runners-up"], [1, 2, 4, 5, 6])]
    series("Gold Cup", "concacaf gold cup", "the football championship of North and Central America", played(a))
    a = [[year(y), name(w), score(s), name(o), v] for y, w, s, o, v in rows("List of European Cup and UEFA Champions League finals", "List of finals", ["Winners", "Runners-up", "Venue"], [0, 2, 3, 4, 6]) if w]
    series("Champions League", "uefa champions league|european cup|ucl|european champions cup|champions cup|european champion clubs' cup", "the cup of the European football champions, until 1992 the European Cup", a)
    # ---------- football leagues ----------
    one = lambda t, near, head, cols: [[year(y), name(w), "", name(o)] for y, w, o in rows(t, near, head, cols) if not re.search(r"(?i)suspend|no champ|not |world war|abandon|expunge|revoked|no title|campionato alta|football league|premier league|declared|cancel", w)]
    series("English league", "premier league|english premier league|epl|english football league|english championship|english football championship|english football champions|england league|first division|english first division", "the English football championship, since 1993 the Premier League", one("List of English football champions", "by season", ["Season", "Champions.*"], [1, 2, 3]))
    a = one("List of German football champions", "Early|Nazi|post-war", ["Champions", "Score", "Runners-up", "Venue"], [0, 1, 3]) + one("List of German football champions", "^Bundesliga", ["Champions", "Runners-up"], [0, 1, 2])
    series("Bundesliga", "german football championship|german championship|german league|german football league|german football champions|german football champion", "the German football championship, since 1964 the Bundesliga", a)
    series("La Liga", "laliga|spanish league|spanish football league|spanish championship|primera division|spanish football championship|spanish football champions", "the Spanish football championship", one("List of Spanish football champions", "Champions", ["Winners", "Runners-up"], [0, 1, 3]))
    a = one("List of Italian football champions", "", ["Winners?", "(Second place|Runners-up)"], [0, 1, 2])
    series("Serie A", "italian league|italian football league|italian championship|scudetto|italian football championship|italian football champions", "the Italian football championship", a)
    # ---------- other team games ----------
    a = []
    for no, d, w, p, o, q in rows2("List of Super Bowl champions", ["Winning team", "Losing team"], [0, 1, 2, 3, 4, 5]):
        a.append([re.search(r"\d{4}", d)[0], name(w), f"{p}-{q}", name(o), "Super Bowl " + no.split()[0]])
    series("Super Bowl", "superbowl|nfl championship|nfl title|nfl|nfl champions|super bowl champions", "the championship of American football", a)
    a = []
    for y, w, r, e in rows("List of NBA champions", "Champions", ["Western champion", "Eastern champion"], [0, 1, 3, 4]):
        x, z = map(int, r.split("–"))
        a.append([y, name(w if x > z else e), f"{max(x, z)}-{min(x, z)}", name(e if x > z else w)])
    series("NBA Finals", "nba|nba championship|nba title|nba finals|nba champions|basketball championship", "the championship of the National Basketball Association", a)
    series("World Series", "mlb|mlb championship|baseball championship|baseball world series|major league baseball", "the championship of American baseball", [[y, name(w), score(s), name(o)] for y, w, s, o in rows("List of World Series champions", "Results", ["Winning team", "Losing team"], [0, 1, 3, 4]) if score(s)])
    series("Stanley Cup", "nhl|nhl championship|stanley cup finals|ice hockey championship nhl", "the championship of the National Hockey League", played([[y, name(w), score(s), name(o)] for y, w, s, o in rows("List of Stanley Cup champions", "1915|NHL", ["Winning team", "Losing team"], [0, 1, 3, 4]) if y != "1919"]))  # 1919 was broken off because of the influenza
    series("Rugby World Cup", "rugby union world cup|men's rugby world cup|world cup in rugby|world cup of rugby", "the World Cup of rugby union for men", played([[y, name(w), score(s), name(o), host(h)] for y, h, w, s, o in rows("Rugby World Cup", "Tournaments", ["Champion", "Runner-up"], [1, 2, 3, 4, 5])]))
    a = [[y, re.sub(r"\d.*", "", w).strip(), "", re.sub(r"\d.*", "", o).strip(), host(h)] for y, h, w, o in rows("Men's Cricket World Cup", "Results", ["Champions", "Runners-up"], [1, 2, 4, 6])]
    series("Cricket World Cup", "men's cricket world cup|world cup in cricket|world cup of cricket|odi world cup|icc cricket world cup", "the World Cup of cricket over 50 overs for men", played(a))
    # ---------- one against all ----------
    series("Formula One", "formula 1|f1|formula 1 world|f1 world|formula one world|f1 world championship|formula one world championship|formula 1 world championship|f1 championship|formula one championship|world drivers' championship|f1 drivers championship|grand prix world championship", "the world championship of drivers in Formula One", [[y, name(w), c] for y, w, c in rows("List of Formula One World Drivers' Champions", "By season", ["Season", "Driver"], [0, 1, 3]) if y != "Season"])
    for key, more in (("Wimbledon", "wimbledon championships|wimbledon title|wimbledon tennis"), ("US Open", "us open tennis|us open in tennis|american open"), ("French Open", "roland garros|roland-garros|french open tennis"), ("Australian Open", "australian open tennis")):
        for sex, pages in (("men", "gentlemen's" if key == "Wimbledon" else "men's"), ("women", "ladies'" if key == "Wimbledon" else "women's")):
            a = [[y, name(w), s.replace("–", "-"), name(o)] for y, w, o, s in rows(f"List of {key} {pages} singles champions", "", ["Year", "Champion", "Runner.up"], [0, 2, 4, 5]) if not re.search(r"(?i)world war|no comp|cancel|not held|tournament", w)]
            if key == "French Open":
                a = [r for r in a if r[0] >= "1925" and not "1941" <= r[0] <= "1945"]  # before 1925 only members of French clubs could play, and the tournaments of the war do not count
            word = "gentlemen's" if sex == "men" else "ladies'"
            full = "|".join(f"{n} {x}" for n in [key.lower()] + more.split("|") for x in (sex + "'s singles", sex + "s singles", word + " singles", sex, sex + "'s", sex + "s", word, word.replace("'", ""))) + "|" + "|".join(f"{x} {n}" for n in [key.lower()] for x in (sex + "'s", word, sex + "s"))
            if sex == "men":
                full += "|" + key.lower() + "|" + more
            series(f"{key}, {sex}", full, f"the singles of {sex} at the {key}" if key != "Wimbledon" else f"the singles of {sex} at Wimbledon", a)
    a = [[y, name(w), t, "", c] for y, c, w, t in rows("List of Tour de France general classification winners", "Winners", ["Year", "Country", "Cyclist"], [0, 1, 2, 3])]
    series("Tour de France", "tour|le tour|tour de france men", "the general classification of the Tour de France", [r for r in played(a) if not re.search(r"(?i)world war|no winner|armstrong|not contested", r[1])])
    series("Masters", "masters tournament|the masters|us masters|masters golf|augusta masters|golf masters", "the Masters Tournament in golf", [[y, name(w), s, joint(name(o))] for y, w, s, o in rows("Masters Tournament", "Winners", ["Winner", "Score"], [0, 1, 2, 5]) if not re.search(r"(?i)cancel|not|world war", w)])


def joint(t):
    """Several who shared the second place, one name after the other: every name there has two words."""
    w = t.replace(" (a)", "").split()
    return " and ".join(filter(None, [", ".join(" ".join(w[k:k + 2]) for k in range(0, len(w) - 2, 2)), " ".join(w[-2:])])) if len(w) > 3 and len(w) % 2 == 0 else " ".join(w)


def rows2(title, head, cols):
    for h, t in tables(title):
        if t and all(w in t[0] for w in head) and len(t) > 12:
            yield from ([r[c] for c in cols] for r in t[1:] if len(r) > max(cols) and re.match(r"([IVXL]+|50)\b", r[0]))


# ---------- Olympic Games ----------
MONTH = "January February March April May June July August September October November December".split()


def games():
    out, total = [], {}
    for season, page in (("summer", "Summer Olympic Games"), ("winter", "Winter Olympic Games")):
        for y, city, land, dates, who in rows(page, "List of", ["Host city", "Dates /Opened by|Games dates /Opened by"], [0 if season == "summer" else 0, 2, 3, 4, 6]):
            d = re.match(r"(\d{1,2}(?: \w+)?(?: \d{4})?\s*[–-]\s*\d{1,2} \w+ \d{4})", dates)
            if re.search(r"(?i)cancel|not held", " ".join((city, dates, who))) or not d or not land:
                print("no games:", y, city, dates[:50])
                continue
            who = who.replace(",", "") if int(y) < 2027 else ""
            city, land = {"1956": ("Melbourne", "Australia") if season == "summer" else (city, land), "2026": ("Milan and Cortina d'Ampezzo", land)}.get(y, (city, land))
            out.append((season, y, city, land, re.sub(r"\s*[–-]\s*", " to ", d[1]), who if who.isdigit() else ""))
    text = "".join("G\t" + "\t".join(g) + "\n" for g in out)
    for season, y, *_ in out:
        f = f"{y} {season.title()} Olympics medal table"
        if int(y) > 2026:
            continue
        t = max((t for _, t in tables(f) if t and "Gold" in t[0]), key=len)
        g, sum_ = [], None
        at = t[0].index("Gold")
        for r in t[1:]:
            if len(r) < at + 4 or not re.fullmatch(r"\d+", r[at].replace(",", "")):
                continue
            v = [int(x.replace(",", "")) for x in r[at:at + 4]]
            n = re.sub(r"\s*\([A-Z]{3}\)|\[.*?\]|[*†‡§^]+", "", r[at - 1]).strip()
            if n.startswith("Total"):
                sum_ = v
            else:
                assert sum(v[:3]) == v[3], (f, r)
                g.append((n, v[:3]))
        got = [sum(v[k] for _, v in g) for k in range(3)]
        if not sum_ or got != sum_[:3]:
            print(f, "the lines add up to", got, "and the page says", sum_)
        g.sort(key=lambda x: [-k for k in x[1]] + [x[0]])
        text += f"M\t{season}\t{y}\t" + ";".join(f"{n}:{a},{b},{c}" for n, (a, b, c) in g) + "\n"
        for n, v in g:
            w = total.setdefault((n, season), [0, 0, 0])
            for k in range(3):
                w[k] += v[k]
    # The table of all games says it a second time
    all_ = {}
    for h, t in tables("All-time Olympic Games medal table")[:4]:
        for r in t:
            if len(r) > 15 and re.fullmatch(r"\d+", r[1]):
                all_[re.sub(r"\s*\([A-Z]{3}\)|\[.*?\]|[*†]", "", r[0]).strip()] = [[int(x.replace(",", "")) for x in r[a:a + 3]] for a in (2, 7)]
    for (n, season), v in sorted(total.items()):
        w = all_.get(n, [None, None])[season == "winter"]
        if w != v:
            print("all games:", n, season, "added up", v, "page", w)
    return text


# ---------- world records ----------
def records():
    text = ""
    want = {"100 m", "200 m", "400 m", "800 m", "1000 m", "1500 m", "Mile", "2000 m", "3000 m", "5000 m", "10,000 m", "10 km (road)", "5 km (road)", "Half marathon", "Marathon", "110 m hurdles", "100 m hurdles", "400 m hurdles", "3000 m steeplechase", "High jump", "Pole vault", "Long jump", "Triple jump", "Shot put", "Discus throw", "Hammer throw", "Javelin throw", "Decathlon", "Heptathlon", "20 km walk (road)", "35 km walk (road)", "50 km walk (road)", "4 × 100 m relay", "4 × 400 m relay", "One hour (track)", "100 km (road)"}
    date = lambda d: re.sub(r"^(\d+) (\w{3})\w* (\d{4})$", lambda m: f"{m[1]} {next(x for x in MONTH if x[:3] == m[2])} {m[3]}", d)
    for sex, t in zip(("men", "women"), (t for h, t in tables("List of world records in athletics") if h in ("Men", "Women"))):
        done = {}
        for r in t[2:]:
            e, mark, note, who, land, day, meet, place = r[0], r[1], r[3], r[6], r[7], r[8], r[9], r[10]
            if e not in want or e in done and not (note == "Mx" or done[e] == "Mx"):
                continue
            if re.search(r"[#Xh]", note.replace("Mx", "")):
                continue
            # Women in a race with men (Mx) and in a race of their own (Wo) have two records on the road
            done[e] = note
            mark = re.sub(r"^(\d+:\d\d:\d\d|\d\d:\d\d)\.00$", r"\1", mark) if "road" in e or "marathon" in e.lower() else mark
            e = e + {"Mx": ", in a race with men", "Wo": ", women alone"}.get(note, "")
            text += "\t".join(("athletics", sex, e, mark, who.replace(" / ", ", "), land, date(day), place)) + "\n"
    n = 0
    for h, t in tables("List of world records in swimming"):
        if n < 2 and h in ("Men", "Women"):
            n += 1
            for r in t[1:]:
                who = re.sub(r"\s*\([\d:.]+\)", "", r[3]).strip(" ;").replace(" ; ", ", ")
                text += "\t".join(("swimming", h.lower(), r[0], r[1], who, r[4], r[5], r[7])) + "\n"
    print("records:", text.count("\n"))
    return text


def scorers():
    """Most goals at one World Cup, and at all of them."""
    text, n = "", 0
    for h, t in tables("FIFA World Cup top goalscorers"):
        if h.startswith("Top goalscorers for each"):
            for r in t[1:]:
                y = re.search(r"\d{4}", r[0])
                if y and len(r) > 3:
                    text += f"T\t{y[0]}\t{r[1]}\t{r[2]}\t{r[3]}\n"
        if h.startswith("Overall top"):
            for r in t[1:]:
                if len(r) > 6 and int(r[3]) >= 9:
                    years = ", ".join(re.findall(r"(?<!\[)\d{4}", r[6]))  # in brackets: went, and did not play
                    text += f"A\t{years}\t{r[1]}\t{r[2].replace('West Germany Germany', 'Germany')}\t{r[3]}\n"
    return text


# ---------- national teams ----------
def matches():
    r = list(csv.DictReader(open(D / "results.csv", encoding="utf-8")))
    pens = {(x["date"], x["home_team"], x["away_team"]): x["winner"] for x in csv.DictReader(open(D / "shootouts.csv", encoding="utf-8"))}
    r = [x for x in r if x["home_score"].isdigit() and x["away_score"].isdigit()]
    count = lambda k: [n for n, _ in collections.Counter(v for x in r for v in k(x)).most_common()]
    teams, cups, lands = count(lambda x: (x["home_team"], x["away_team"])), count(lambda x: (x["tournament"],)), count(lambda x: (x["country"],))
    ti, ci, li = ({n: k for k, n in enumerate(v)} for v in (teams, cups, lands))
    # A line for each year: month and day, the two teams, the goals, the tournament, the country if it is not that of the
    # first team, and who won on penalties
    text, last = "|".join(teams) + "\n" + "|".join(cups) + "\n" + "|".join(lands) + "\n", ""
    left = 0
    for x in sorted(r, key=lambda x: x["date"]):
        y, m, d = x["date"].split("-")
        if y != last:
            text, last = text + ("\n" if last else "") + y + ":", y
        p = pens.pop((x["date"], x["home_team"], x["away_team"]), "")
        home = x["neutral"] == "FALSE"
        text += f"{m}{d},{ti[x['home_team']]},{ti[x['away_team']]},{x['home_score']},{x['away_score']},{ci[x['tournament']]}" + ("" if home and not p else f",{'' if home else li[x['country']]}") + (f",{1 if p == x['home_team'] else 2}" if p else "") + ";"
    print(f"matches: {len(r)}, {r[0]['date']} to {r[-1]['date']}, teams {len(teams)}, shoot-outs without a match {len(pens)}")
    # The finals of the World Cup, a second time
    for s in SERIES[:1]:
        for l in s.splitlines()[1:]:
            y, w, sc, o, *_ = l.split("\t")
            f = [x for x in r if x["tournament"] == "FIFA World Cup" and x["date"][:4] == y and {x["home_team"], x["away_team"]} == {w.replace("West ", ""), o.replace("West ", "")}]
            if not any(sorted(sc[:3].split("-")) == sorted((x["home_score"], x["away_score"])) for x in f):
                print("final", l, f[-1:] and dict(f[-1]))
    return text + "\n"


# ---------- names: what a question is recognised by, so it is with the program and not in a pack ----------
TEAMS = {"United States": "usa|us|u.s.|u.s.a.|america|united states of america|usmnt", "Netherlands": "holland|the netherlands|dutch", "Republic of Ireland": "ireland|eire", "Czech Republic": "czechia", "Turkey": "turkiye", "South Korea": "korea|korea republic", "China": "china pr", "Ivory Coast": "cote d'ivoire", "DR Congo": "congo dr|democratic republic of the congo", "German DR": "east germany|gdr", "Russia": "soviet union|ussr", "Bosnia and Herzegovina": "bosnia", "United Arab Emirates": "uae|emirates", "Germany": "west germany|german|germans", "Trinidad and Tobago": "trinidad", "Eswatini": "swaziland", "Czechoslovakia": "", "North Macedonia": "macedonia", "England": "english|three lions", "Brazil": "brasil|brazilian|selecao", "France": "french|les bleus", "Italy": "italian|azzurri", "Spain": "spanish|la roja", "Argentina": "argentine|albiceleste"}


def names(games_):
    text = "".join("s " + l.split("\t")[0] + "\n" for l in (SRC / "sports.txt").read_text(encoding="utf-8").splitlines() if l[0] != "#")
    for s in SERIES:
        key, more = s[2:].split("\t")[:2]
        text += f"c {key}|{more}\n"
    many = collections.Counter(t for x in csv.DictReader(open(D / "results.csv", encoding="utf-8")) for t in (x["home_team"], x["away_team"]))
    assert not set(TEAMS) - set(many), set(TEAMS) - set(many)
    nations = {n.split(":")[0] for l in games_.splitlines() if l[0] == "M" for n in l.split("\t")[3].split(";")}
    more = {"Great Britain": "united kingdom|uk|gb|britain|team gb|england", "Soviet Union": "ussr|cccp", "East Germany": "gdr|german democratic republic", "West Germany": "frg", "Chinese Taipei": "taiwan", "ROC": "russian olympic committee", "Unified Team": "eun", "Ireland": "republic of ireland", "Ivory Coast": "cote d'ivoire"}
    text += "".join(f"m {n}{'|' + more[n] if n in more else ''}\n" for n in sorted(nations) if n not in many or n in more or many[n] < 40)
    # Regions and islands outside FIFA with a handful of matches stay in the pack and are not offered by name
    return text + "".join(f"t {n}{'|' + TEAMS[n] if TEAMS.get(n) else ''}\n" for n, k in sorted(many.items()) if k >= 40)


if __name__ == "__main__":
    champions()
    games_ = games()
    for name_, t in (("champions", "".join(SERIES) + "= scorers\n" + scorers()), ("records", records()), ("matches", matches()), ("games", games_), ("names", names(games_))):
        (SRC / (name_ + ".txt")).write_text(t, encoding="utf-8")
        print(name_, len(t.encode()))
