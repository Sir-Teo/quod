#!/usr/bin/env python3
"""Makes src/champions.txt, src/games.txt, src/matches.txt and src/names.txt out of files that were fetched on 25 and 26 December 2026.

    build.py <folder>

items.jsonl, teams.jsonl:  entities of Wikidata (CC0 1.0), cut out of the dump: seasons, finals, Games, winners; teams at the Games
index.tsv, labels.tsv:     which entity is which season, and the names of all entities
results.csv, shootouts.csv, goalscorers.csv, former_names.csv: github.com/martj42/international_results (CC0 1.0), men
w_results.csv, w_shootouts.csv:                                 github.com/martj42/womens-international-results (CC0 1.0)
drivers.csv, constructors.csv, seasons-driver-standings.csv, races-race-results.csv: github.com/f1db/f1db (CC BY 4.0)

By hand, each line with its source: tools/heads.tsv (what the titles are called), tools/names.tsv (how a winner was called at
the time, a name that Wikidata has among the other names), tools/own.tsv (what is missing or wrong there), tools/medals.tsv.
What two of the sources say differently is printed. src/records.txt is a list by hand; DATA-LICENSES.md says where from.
"""
import collections, csv, datetime, json, pathlib, re, sys

D, SRC = pathlib.Path(sys.argv[1]), pathlib.Path(__file__).resolve().parent.parent / "src"
TOOLS = pathlib.Path(__file__).resolve().parent
read = lambda n: list(csv.DictReader(open(D / n, encoding="utf-8")))
hand = lambda n: [l.split("\t") for l in (TOOLS / n).read_text(encoding="utf-8").splitlines() if l and l[0] != "#"]
LABEL = dict(l.rstrip("\n").split("\t") for l in open(D / "labels.tsv", encoding="utf-8"))
HEADS = hand("heads.tsv")


def called(q):
    t = re.sub(r"\s*\([^)]*\)$", "", LABEL.get(q, q))
    t = re.sub(r"\s+(men's |women's )?national .*team$", "", t)
    return re.sub(r"^(A\.?F\.?C\.?|A\.?C\.?|FC|SS|SSC|US|UC|AS|CA|CD|RC|VfB|VfL|SV) (?=\w)|( A\.?F\.?C\.?| F\.?C\.?| CF| BC| Calcio)$", "", t)


# ---------- champions: a head "= key | names | what is won | words for the other one" and a line for each year ----------
KIND = {"Euro": "European Championship", "Copa": "Copa América", "Afcon": "Africa Cup of Nations", "Asian": "Asian Cup", "Gold": "Gold Cup", "Women World Cup": "Women's World Cup", "CL": "Champions League", "Eng": "English league", "Ger": "Bundesliga", "Spa": "La Liga", "Ita": "Serie A", "SB": "Super Bowl", "NBA": "NBA Finals", "WS": "World Series", "SC": "Stanley Cup", "RWC": "Rugby World Cup", "CWC": "Cricket World Cup", "TdF": "Tour de France", "Mas": "Masters"}
LEAGUES = {"English league", "Bundesliga", "La Liga", "Serie A"}


def seasons():
    """Every season and final of Wikidata by title and year: the title of the item, and its statements."""
    kind = {q: (k, t) for q, k, t in (l.rstrip("\n").split("\t") for l in open(D / "index.tsv", encoding="utf-8"))}
    out = collections.defaultdict(dict)
    for l in open(D / "items.jsonl", encoding="utf-8"):
        j = json.loads(l)
        if j["id"] not in kind or "P" not in j:
            continue
        k, t = kind[j["id"]]
        m = re.search(r"(\d{4})(?:[–-](\d{2,4}))?", t)
        if k == "SB":
            days = [s[1][0] for p in ("P585", "P580") for s in j["P"].get(p, []) if isinstance(s[1], list)]
            y = int(days[0][1:5]) if days else 0
        elif not m:
            continue
        else:
            y = int(m[1])
            if m[2]:  # the season 1999-2000 ends in 2000
                y = y // 100 * 100 + int(m[2][-2:]) + (100 if int(m[2][-2:]) < y % 100 else 0)
        if re.search("Singles|singles", t) or k == "Ten":
            if re.search("Covered|World Hard|doubles", t):
                continue
            town = next((n for n, p in (("Wimbledon", "Wimbledon"), ("US Open", r"US Open|U\.S\."), ("French Open", "French"), ("Australian Open", "Austral")) if re.search(p, t)), None)
            key = f"{town}, {'women' if re.search('Women|Ladies', t) else 'men'}"
        else:
            key = KIND.get(k, k)
        # The second league took over the name in 1993; the other lines are cups with the same title
        if "playoffs" in t or k == "Eng" and "Football League" in t and y > 1992 or k == "Gold" and y < 1991 or k == "WS" and y < 1903 or (key, y) in (("Rugby World Cup", 2021), ("Copa América", 2025)):
            continue
        if k == "TdF" and 1998 < y < 2006:  # taken away, and nobody was named instead
            continue
        out[key, y][t] = j["P"]
    return out


best = lambda v: [s for s in v if s[0] == "p"] or [s for s in v if s[0] == "n"]
rank = lambda s: s[2]["P1352"][0][0] if isinstance(s[2].get("P1352", [0])[0], list) else ""


def cups():
    """The finals of national teams: title, year, day, winner, result, second, countries."""
    late = collections.defaultdict(int)
    for g in read("goalscorers.csv"):
        if g["minute"].isdigit():
            late[g["date"], g["home_team"]] = max(late[g["date"], g["home_team"]], int(g["minute"]))
    former = read("former_names.csv")

    def then(n, d):
        if n == "Germany" and "1950" < d < "1990-10-03":
            return "West Germany"
        return next((x["former"].replace("ï", "i") for x in former if x["current"] == n and x["start_date"] <= d <= x["end_date"]), n)

    # Years in which a round of all against all gave the title, and those with more than one match for it
    league = {"Copa América": "1916 1917 1920 1921 1923 1924 1925 1926 1927 1929 1935 1939 1941 1942 1945 1946 1947 1955 1956 1957 1959 1963 1967 1989 1991", "Africa Cup of Nations": "1959 1976", "Asian Cup": "1956 1960 1964 1968"}
    legs = {("Copa América", 1975), ("Copa América", 1979), ("Copa América", 1983), ("European Championship", 1968), ("Africa Cup of Nations", 1974)}
    out = {}
    for f, key, name in (("", "World Cup", "FIFA World Cup"), ("w_", "Women's World Cup", "FIFA World Cup"), ("", "European Championship", "UEFA Euro"), ("", "Copa América", "Copa América"), ("", "Africa Cup of Nations", "African Cup of Nations"), ("", "Asian Cup", "AFC Asian Cup"), ("", "Gold Cup", "Gold Cup")):
        r = sorted((x for x in read(f + "results.csv") if x["tournament"] == name and x["home_score"].isdigit()), key=lambda x: x["date"])
        pens = {(x["date"], x["home_team"]): x["winner"] for x in read(f + "shootouts.csv")}
        eds = []
        for x in r:
            d = datetime.date.fromisoformat(x["date"])
            if not eds or (d - datetime.date.fromisoformat(eds[-1][-1]["date"])).days > 100:
                eds.append([])
            eds[-1].append(x)
        for e in eds:
            end = e[-1]["date"]
            n = collections.Counter(x["country"] for x in e)
            hosts = [then(c, end) for c, _ in n.most_common()]
            out.setdefault((key, int(end[:4])), []).append((end, e, hosts, league.get(key, "").split(), legs, pens, late, then))
    return out


def champions():
    S, own, C = seasons(), {(k, y): v for k, y, *v in hand("own.tsv")}, cups()
    names = {}
    for q, name, key, years in hand("names.tsv"):
        for y in years.split(",") or [""]:
            names[q, key, y] = name
    text = ""

    def say(q, key, y):
        return names.get((q, key, str(y))) or names.get((q, key, "")) or called(q)

    f1 = {}
    drv, con = ({x["id"]: x["name"] for x in read(n + ".csv")} for n in ("drivers", "constructors"))
    top = {x["year"]: x["driverId"] for x in read("seasons-driver-standings.csv") if x["positionNumber"] == "1"}
    cars = collections.defaultdict(list)
    for x in read("races-race-results.csv"):
        if top.get(x["year"]) == x["driverId"] and con[x["constructorId"]] not in cars[x["year"]]:
            cars[x["year"]].append(con[x["constructorId"]])
    where = dict(hand("places.tsv"))
    for key, more, what, same in HEADS:
        lines, years = [], sorted({y for k, y in S if k == key} | {int(re.sub(r"\D.*", "", y)) for k, y in own if k == key})
        for y in years if key != "Formula One" else ():
            items = S.get((key, y), {})
            mine = own.get((key, str(y)))
            win, second, score, place = None, "", "", ""
            for t, P in items.items():
                r1 = [s[1] for s in P.get("P2321", []) if rank(s) == "+1"]
                w = [s[1] for s in best(P.get("P1346", [])) if isinstance(s[1], str) and s[1][0] == "Q"]
                if key == "Tour de France":  # first and second of the general classification, not of the mountains or the points
                    a, b = ([s[1] for s in P.get("P1346", []) if place_ in s[2].get("P2501", [])] for place_ in ("Q20882667", "Q20882668"))
                    w = (a or r1 or w)[:1]
                    second = say(b[0], key, y) if b else ""
                win = win or (w[0] if len(set(w)) == 1 else None)
                parts = best(P.get("P1923", []))
                two = [s for s in P.get("P2321", []) + parts if rank(s) == "+2"]
                if len(parts) == 2 and win in (s[1] for s in parts):
                    second = say(next(s[1] for s in parts if s[1] != win), key, y)
                    v = sorted((int(s[2]["P1351"][0][0]) for s in parts if "P1351" in s[2]), reverse=True)
                    if len(v) == 2:
                        score = f"{v[0]}-{v[1]}" + (", won on penalties" if v[0] == v[1] else "")
                elif two and not second and key not in ("Rugby World Cup", "Cricket World Cup"):
                    second = say(two[0][1], key, y)
                if key == "Super Bowl":
                    place = t
                if key == "Champions League" and "final" in t:
                    place = place or max((where[s[1]] for s in P.get("P276", []) if s[1] in where), key=len, default="")  # the stadium rather than the town
            who = mine[0] if mine and mine[0] not in "-=" else say(win, key, y) if win else ""
            for end, e, hosts, league, legs, pens, late, then in C.get((key, y)) or C.get((key, y + 1), []) if key in {k for k, _ in C} else []:
                if end[:4] != str(y) and (key, int(end[:4])) in S:
                    continue
                if len(C.get((key, y), [])) > 1:
                    who = ""  # two in one year: see own.tsv
                    continue
                place = " and ".join([", ".join(hosts[:-1]), hosts[-1]] if len(hosts) > 1 else hosts) if len(hosts) < 5 else ""
                score = second = ""
                if str(y) in league:
                    who = then(who, end)
                    continue
                plain = lambda n: win and called(win) == n or then(n, end) == who or n == who
                fin = [x for x in e if plain(x["home_team"]) or plain(x["away_team"])][-1:]
                if not who or not fin:
                    print("no final:", key, y, who)
                    continue
                pair = {fin[0]["home_team"], fin[0]["away_team"]}
                if (key, y) in legs:
                    fin = [x for x in e if {x["home_team"], x["away_team"]} == pair][-3 if key == "Copa América" else -2:]
                    if key == "Copa América":
                        place = "home and away"
                said = []
                for x in fin:
                    home = plain(x["home_team"])
                    a, b = int(x["home_score"]), int(x["away_score"])
                    if not home:
                        a, b = b, a
                    p = pens.get((x["date"], x["home_team"]))
                    if a < b and len(fin) == 1 or a == b and len(fin) == 1 and not p:
                        print("the winner did not win:", key, y, who, dict(x))
                    said.append(f"{a}-{b}" + (", won on penalties" if p else " after extra time" if late[x["date"], x["home_team"]] > 90 and key != "Women's World Cup" else ""))
                score = ", then ".join(said) if len(said) < 3 else ", ".join(said[:-1]) + " and " + said[-1]
                second = then(next(n for n in pair if not plain(n)), end)
                who = then(next(n for n in pair if plain(n)), end)
            if mine:  # "=" keeps what the sources say, "-" takes it away
                who, score, second, place = ("" if m == "-" else o if m == "=" else m for m, o in zip(mine, (who, score, second, place)))
            if who:
                lines.append((str(y), who, score, second, place))
        lines += [(y[:4], *("" if m in "-=" else m for m in v[:4])) for (k, y), v in own.items() if k == key and " " in y]
        if key == "Formula One":
            lines = [(y, drv[q], " and ".join(cars[y]), "", "") for y, q in top.items()]
        lines.sort(key=lambda l: l[0])
        text += f"= {key}\t{more}\t{what}\t{same}\n" + "".join("\t".join(l).rstrip("\t") + "\n" for l in lines)
    return text


def scorers():
    """Most goals at one World Cup, and at all of them."""
    cup = {(x["date"], x["home_team"], x["away_team"]) for x in read("results.csv") if x["tournament"] == "FIFA World Cup"}
    one, all_, years = collections.Counter(), collections.Counter(), collections.defaultdict(set)
    for g in read("goalscorers.csv"):
        if (g["date"], g["home_team"], g["away_team"]) in cup and g["own_goal"] != "TRUE":
            y = g["date"][:4]
            if (g["date"], g["scorer"], g["minute"]) == ("1958-06-24", "Didi", "52"):
                g["scorer"] = "Pelé"  # the second goal against France: guinnessworldrecords.com, fff.fr
            team = "West Germany" if g["team"] == "Germany" and "1950" < y < "1991" else "Soviet Union" if g["team"] == "Russia" and y < "1991" else g["team"]
            one[y, g["scorer"], team] += 1
            all_[g["scorer"], g["team"]] += 1
            years[g["scorer"], g["team"]].add(y)
    text = ""
    for (who, team), n in sorted(all_.items(), key=lambda x: (-x[1], x[0])):
        if n >= 9:
            then = "West " * (team == "Germany" and max(years[who, team]) < "1990") + team
            text += f"A\t{', '.join(sorted(years[who, team]))}\t{who}\t{then}\t{n}\n"
    for y in sorted({k[0] for k in one}):
        top = max(n for k, n in one.items() if k[0] == y)
        text += "".join(f"T\t{y}\t{k[1]}\t{k[2]}\t{n}\n" for k, n in sorted(one.items()) if k[0] == y and n == top)
    return text


# ---------- Olympic Games: G season, year, town, country, days, people; M season, year, teams ----------
# The numbers of the pages of Olympedia for the Games on which Wikidata is silent or behind the decisions about doping
PAGES = {("summer", y): n for y, n in ((1896, 1), (1900, 2), (1904, 3), (1912, 6), (1920, 7), (1924, 8), (1928, 9), (1932, 10), (1936, 11), (1948, 12), (1952, 13), (1960, 15), (1996, 24), (2000, 25), (2004, 26), (2012, 54), (2016, 59), (2020, 61), (2024, 63))} | {("winter", y): n for y, n in ((1924, 29), (2010, 57), (2014, 58), (2022, 62))}


def counted(page):
    """Medals by country, counted event by event, without those in art, mountaineering and flying (1912 to 1948), which the usual tables leave out."""
    n = collections.defaultdict(lambda: [0, 0, 0])
    text = re.sub(r"<h2>(Architecture|Literature|Music|Painting|Sculpture|Alpinism|Aeronautics)</h2>.*?(?=<h2>|$)", "", (D / "olympedia" / str(page)).read_text(encoding="utf-8"), flags=re.S)
    for row in re.findall(r'<tr class="top.*?</tr>', text, re.S):
        cells = re.findall(r"<td.*?</td>", row, re.S)
        for k, c in enumerate(cells[2:7:2]):
            for code in re.findall(r'/countries/([A-Z]{3})"', c):
                n[code][k] += 1
    return n


def games():
    E = {j["id"]: j["P"] for j in map(json.loads, open(D / "teams.jsonl", encoding="utf-8")) if "P" in j}
    by_hand = hand("medals.tsv")
    code = {c: n for k, c, n in (l[:3] for l in by_hand if l[0] == "C")}
    text, table = "".join("G\t" + "\t".join(l[1:]) + "\n" for l in by_hand if l[0] == "G"), collections.defaultdict(dict)
    for s, y, n, q in (l.rstrip("\n").split("\t") for l in open(D / "teams.tsv", encoding="utf-8")):
        v = [[int(x[0]) for m in E.get(q, {}).get("P166", []) if m[1] == k and m[0] != "d" for x in m[2].get("P1114", [])] for k in ("Q15243387", "Q15889641", "Q15889643")]
        if any(v):
            table[s, int(y)][n] = [x[0] if x else 0 for x in v]
    for (s, y), page in PAGES.items():
        was, table[s, y] = table[s, y], {code.get(f"{c} {y}") or code[c]: v for c, v in counted(page).items()}
        off = [n for n in was if was[n] != table[s, y].get(n)]
        print(f"{y} {s}: {len(table[s, y])} teams counted, other figures in Wikidata: {', '.join(off) or 'none'}")
    for l in by_hand:
        if l[0] == "M":
            for r in l[3].split(";"):
                n, v = r.split(":")
                table[l[1], int(l[2])][n] = [int(x) for x in v.split(",")]
    for (s, y), t in sorted(table.items()):
        text += f"M\t{s}\t{y}\t" + ";".join(f"{n}:{a},{b},{c}" for n, (a, b, c) in sorted(t.items(), key=lambda x: ([-k for k in x[1]], x[0]))) + "\n"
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
    return text + "\n"


# ---------- names: what a question is recognised by, so it is with the program and not in a pack ----------
TEAMS = {"United States": "usa|us|u.s.|u.s.a.|america|united states of america|usmnt", "Netherlands": "holland|the netherlands|dutch", "Republic of Ireland": "ireland|eire", "Czech Republic": "czechia", "Turkey": "turkiye", "South Korea": "korea|korea republic", "China": "china pr", "Ivory Coast": "cote d'ivoire", "DR Congo": "congo dr|democratic republic of the congo", "German DR": "east germany|gdr", "Russia": "soviet union|ussr", "Bosnia and Herzegovina": "bosnia", "United Arab Emirates": "uae|emirates", "Germany": "west germany|german|germans", "Trinidad and Tobago": "trinidad", "Eswatini": "swaziland", "Czechoslovakia": "", "North Macedonia": "macedonia", "England": "english|three lions", "Brazil": "brasil|brazilian|selecao", "France": "french|les bleus", "Italy": "italian|azzurri", "Spain": "spanish|la roja", "Argentina": "argentine|albiceleste"}


def names(games_):
    text = "".join("s " + l.split("\t")[0] + "\n" for l in (SRC / "sports.txt").read_text(encoding="utf-8").splitlines() if l[0] != "#")
    for key, more, *_ in HEADS:
        text += f"c {key}|{more}\n"
    many = collections.Counter(t for x in csv.DictReader(open(D / "results.csv", encoding="utf-8")) for t in (x["home_team"], x["away_team"]))
    assert not set(TEAMS) - set(many), set(TEAMS) - set(many)
    nations = {n.split(":")[0] for l in games_.splitlines() if l[0] == "M" for n in l.split("\t")[3].split(";")}
    more = {"Great Britain": "united kingdom|uk|gb|britain|team gb|england", "Soviet Union": "ussr|cccp", "East Germany": "gdr|german democratic republic", "West Germany": "frg", "Chinese Taipei": "taiwan", "ROC": "russian olympic committee", "Unified Team": "eun", "Ireland": "republic of ireland", "Ivory Coast": "cote d'ivoire"}
    text += "".join(f"m {n}{'|' + more[n] if n in more else ''}\n" for n in sorted(nations) if n not in many or n in more or many[n] < 40)
    # Regions and islands outside FIFA with a handful of matches stay in the pack and are not offered by name
    return text + "".join(f"t {n}{'|' + TEAMS[n] if TEAMS.get(n) else ''}\n" for n, k in sorted(many.items()) if k >= 40)


if __name__ == "__main__":
    games_ = games()
    for name_, t in (("champions", champions() + "= scorers\n" + scorers()), ("matches", matches()), ("games", games_), ("names", names(games_))):
        (SRC / (name_ + ".txt")).write_text(t, encoding="utf-8")
        print(name_, len(t.encode()))
