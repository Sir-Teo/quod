"""Compares the area with other programs: Python's datetime and zoneinfo, and the packages convertdate, pyluach, lunardate, holidays, dateutil.

    v/bin/pip install tzdata convertdate pyluach lunardate holidays
    v/bin/python areas/clock/tools/referee.py target/debug/quod-all
"""
import datetime as dt, os, random, re, subprocess, sys
os.environ["PYTHONTZPATH"] = ""  # the tzdata of the package and not that of the machine
import convertdate as cd, holidays, lunardate, zoneinfo
from dateutil.easter import easter
from pyluach import dates as heb

R = random.Random(7)
asked = []
def ask(call, want):
    asked.append((call, want))
def obj(d):
    t = f", {d.hour}, {d.minute}, {d.second}" if isinstance(d, dt.datetime) else ""
    return f"DateObject[{{{d.year}, {d.month}, {d.day}{t}}}]"
def some(a, b):
    return dt.date.fromordinal(R.randint(dt.date(a, 1, 1).toordinal(), dt.date(b, 12, 31).toordinal()))
MONTHS = ["January", "February", "March", "April", "May", "June", "July", "August", "September", "October", "November", "December"]
HEB = {1: "Nisan", 2: "Iyar", 3: "Sivan", 4: "Tammuz", 5: "Av", 6: "Elul", 7: "Tishri", 8: "Heshvan", 9: "Kislev", 10: "Tevet", 11: "Shevat", 12: "Adar", 13: "Adar II"}
ISL = ["Muharram", "Safar", "Rabi al-Awwal", "Rabi al-Thani", "Jumada al-Awwal", "Jumada al-Thani", "Rajab", "Shaban", "Ramadan", "Shawwal", "Dhu al-Qadah", "Dhu al-Hijjah"]
PER = ["Farvardin", "Ordibehesht", "Khordad", "Tir", "Mordad", "Shahrivar", "Mehr", "Aban", "Azar", "Dey", "Bahman", "Esfand"]
SAKA = ["Chaitra", "Vaisakha", "Jyaishtha", "Ashadha", "Shravana", "Bhadra", "Ashvin", "Kartik", "Agrahayana", "Pausha", "Magha", "Phalguna"]
COP = ["Thout", "Paopi", "Hathor", "Koiak", "Tobi", "Meshir", "Paremhat", "Parmouti", "Pashons", "Paoni", "Epip", "Mesori", "Pi Kogi Enavot"]
FRE = ["Vendémiaire", "Brumaire", "Frimaire", "Nivôse", "Pluviôse", "Ventôse", "Germinal", "Floréal", "Prairial", "Messidor", "Thermidor", "Fructidor"]
def text(t):
    return f'"{t}"'

for _ in range(300):
    d = some(1, 9998)
    ask(f"IsoWeek[{obj(d)}]", str(d.isocalendar()[1]))
    n = R.randint(-20000, 20000)
    if 1 <= d.toordinal() + n <= dt.date.max.toordinal():
        ask(f"DatePlus[{obj(d)}, {n}]", obj(d + dt.timedelta(n)))
    ask(f"DayName[{obj(d)}]", text(d.strftime("%A")))
    m = dt.datetime.combine(some(1900, 2100), dt.time(R.randint(0, 23), R.randint(0, 59), R.randint(0, 59)))
    ask(f"UnixTime[{obj(m)}]", str(int(m.replace(tzinfo=dt.timezone.utc).timestamp())))
    ask(f"FromUnixTime[{int(m.replace(tzinfo=dt.timezone.utc).timestamp())}]", obj(m))
for _ in range(300):
    d = some(1, 6000 - 3761)
    h = heb.GregorianDate(d.year, d.month, d.day).to_heb()
    leap = (7 * h.year + 1) % 19 < 7
    ask(f"HebrewDate[{obj(d)}]", text(f"{h.day} {'Adar I' if leap and h.month == 12 else HEB[h.month]} {h.year}"))
    d = some(700, 2500)
    y, m, k = cd.islamic.from_gregorian(d.year, d.month, d.day)
    ask(f"IslamicDate[{obj(d)}]", text(f"{int(k)} {ISL[m - 1]} {y} AH"))
    y, m, k = cd.julian.from_gregorian(d.year, d.month, d.day)
    ask(f"JulianCalendar[{obj(d)}]", text(f"{int(k)} {MONTHS[m - 1]} {y}"))
    y, m, k = cd.coptic.from_gregorian(d.year, d.month, d.day)
    ask(f'CalendarConvert[{obj(d)}, "coptic"]', text(f"{int(k)} {COP[m - 1]} {y}"))
    d = some(1926, 2123)
    y, m, k = cd.persian.from_gregorian(d.year, d.month, d.day)
    ask(f'CalendarConvert[{obj(d)}, "persian"]', text(f"{int(k)} {PER[m - 1]} {y}"))
    d = some(1958, 2500)
    y, m, k = cd.indian_civil.from_gregorian(d.year, d.month, d.day)
    ask(f'CalendarConvert[{obj(d)}, "indian"]', text(f"{int(k)} {SAKA[m - 1]} {y} Saka"))
    d = some(1793, 1804)
    y, m, k = cd.french_republican.from_gregorian(d.year, d.month, d.day)
    ask(f"FrenchRepublicanDate[{obj(d)}]", text(f"{int(k)} {FRE[m - 1]} {y}" if m < 13 else f"day {int(k)} of the Sansculottides, year {y}"))
    d = some(1, 3000)
    jd = d.toordinal() + 1721424.5
    count = ".".join(map(str, cd.mayan.from_jd(jd)))
    ask(f"StringTake[MayaDate[{obj(d)}], {len(count)}]", text(count))
for y in range(1901, 2099):
    a, b = lunardate.LunarDate(y, 1, 1).to_solar_date(), lunardate.LunarDate(y + 1, 1, 1).to_solar_date()
    ask(f"Part[ChineseYear[{y}], 2]", f'"begins" -> {obj(a)}')
    d = some(y, y)
    l = lunardate.LunarDate.from_solar_date(d.year, d.month, d.day)
    ask(f'StringSplit[CalendarConvert[{obj(d)}, "chinese"], " in the"][[1]]', text(f"day {l.day} of {'the second ' if l.isLeapMonth else ''}month {l.month}"))
for y in range(1600, 2400, 7):
    ask(f"EasterDate[{y}]", obj(easter(y)))
    ask(f"OrthodoxEaster[{y}]", obj(easter(y, 2)))
for y in range(1901, 2238):
    for name, m, k in [("rosh hashanah", 7, 1), ("hanukkah", 9, 25), ("purim", 13, 14), ("yom kippur", 7, 10), ("shavuot", 3, 6)]:
        hy = y + 3761 if m in (7, 9) else y + 3760
        mm = 12 if name == "purim" and (7 * hy + 1) % 19 >= 7 else m
        ask(f'HolidayDate["{name}", {y}]', obj(heb.HebrewDate(hy, mm, k).to_pydate()))
NAMES = {"US": "US", "GB": "UK", "IE": "Ireland", "CA": "Canada", "NZ": "New Zealand", "DE": "Germany", "AT": "Austria", "FR": "France", "BE": "Belgium", "ES": "Spain", "PL": "Poland", "NO": "Norway", "SE": "Sweden", "DK": "Denmark", "PT": "Portugal"}
for code, name in NAMES.items():
    for y in range(2023, 2041):
        sub = {"GB": "ENG"}.get(code)
        v = holidays.country_holidays(code, years=y, subdiv=sub, observed=code in ("US", "GB", "NZ"), categories=("government", "public") if code == "CA" else None)
        if code == "SE":
            days = {d for d, n in v.items() if n not in ("Söndag", "Sunday")}
        else:
            days = set(v)
        if code == "BE":  # the law of 1974 does not name the two Sundays
            days -= {easter(y), easter(y) + dt.timedelta(49)}
        ask(f'Union[Map[DateList[Part[#, 2]] &, PublicHolidays["{name}", {y}]]]', "{" + ", ".join(f"{{{d.year}, {d.month}, {d.day}, 0, 0, 0}}" for d in sorted(days) if d.year == y) + "}")
PLACES = ["Tokyo", "New York", "London", "Berlin", "Sydney", "Kolkata", "Kathmandu", "Los Angeles", "Sao Paulo", "Cairo", "Casablanca", "Dublin", "Auckland", "Adelaide", "Lord Howe", "Tehran", "Nuuk", "St Johns", "Apia", "Moscow", "Jerusalem", "Chatham", "Troll", "Santiago", "Havana", "Vancouver", "Honolulu", "Istanbul", "Pyongyang", "Caracas"]
zone = {z.split("/")[-1].replace("_", " "): z for z in sorted(zoneinfo.available_timezones()) if "/" in z and not z.startswith(("Etc", "US/", "Brazil", "Canada", "Mexico", "Chile", "posix", "right"))}
zone |= {"New York": "America/New_York", "Louisville": "America/Louisville"}
rows = [l.split("\t")[0] for l in open(os.path.join(os.path.dirname(__file__), "..", "src", "zones.txt"), encoding="utf-8") if "/" in l.split("\t")[0] and l[0].isalpha()]
for k in range(3000):
    n = R.choice(PLACES) if k % 3 else R.choice(rows)
    m = dt.datetime.combine(some(2000, 2090), dt.time(R.randint(0, 23), R.randint(0, 59)))
    if k % 2:  # near a change
        z = zoneinfo.ZoneInfo(zone.get(n, n))
        m = m.replace(month=R.choice([3, 4, 9, 10, 11]))if m.day < 31 and not (m.month == 2) else m
    there = m.replace(tzinfo=dt.timezone.utc).astimezone(zoneinfo.ZoneInfo(zone.get(n, n)))
    ask(f'LocalTime["{n}", {obj(m)}]', obj(there.replace(tzinfo=None)))
for _ in range(1500):
    a, b = R.choice(PLACES), R.choice(PLACES)
    m = dt.datetime.combine(some(2000, 2090), dt.time(R.randint(0, 23), R.choice([0, 15, 30, 45])))
    here = m.replace(tzinfo=zoneinfo.ZoneInfo(zone[a]))
    back = here.astimezone(dt.timezone.utc).astimezone(zoneinfo.ZoneInfo(zone[a])).replace(tzinfo=None)
    want = obj(here.astimezone(zoneinfo.ZoneInfo(zone[b])).replace(tzinfo=None)) if back == m else "never show"
    ask(f'TimeZoneConvert[TimeObject[{{{m.hour}, {m.minute}, 0}}], "{a}", "{b}", {obj(m.date())}]', want)

# ---------- days in several notations, steps and distances ----------
from dateutil.relativedelta import relativedelta as later
def parts(d):
    return f"{{{d.year}, {d.month}, {d.day}}}"
def weekdays(a, b):  # from a on, without b
    return sum(1 for k in range((b - a).days) if (a + dt.timedelta(k)).weekday() < 5)
def spread(a, b):  # the longest step of whole months that stays before b, and the days that are left
    n = (b.year - a.year) * 12 + b.month - a.month
    n -= a + later(months=n) > b
    return n, (b - (a + later(months=n))).days
for k in range(2000):
    d, e = some(1, 9000), None
    e = min(dt.date(9990, 1, 1), d + dt.timedelta(R.randint(0, 900)))
    how = [parts(d), obj(d), text(f"{d.day} {MONTHS[d.month - 1]} {d.year}") if d.year > 999 else parts(d), text(d.isoformat())][k % 4]
    iso = d.isocalendar()
    ask(f'DateString[{how}, "ISODate"]', text(d.isoformat()))
    ask(f'DateString[{how}, "ISOWeekDate"]', text(f"{iso[0]:04}-W{iso[1]:02}-{iso[2]}"))
    ask(f'DateString[{how}, {{"DayName", ", ", "MonthName", " ", "DayShort", ", ", "Year"}}]', text(f"{d:%A}, {MONTHS[d.month - 1]} {d.day}, {d.year:04}"))
    ask(f'DateValue[{how}, {{"DayOfYear", "Quarter", "Week"}}]', f"{{{d.timetuple().tm_yday}, {(d.month + 2) // 3}, {iso[1]}}}")
    ask(f"DateList[{how}]", f"{{{d.year}, {d.month}, {d.day}, 0, 0, 0}}")
    n = R.randint(-60, 60)
    if 1 < d.year + n // 12 < 9990:
        ask(f'DatePlus[{how}, {{{n}, "Month"}}]', obj(d + later(months=n)))
        ask(f'DatePlus[{how}, {{{{{n // 12}, "Year"}}, {{{n}, "Week"}}}}]', obj(d + later(years=n // 12) + dt.timedelta(7 * n)))
    ask(f"DateDifference[{how}, {obj(e)}]", f'Quantity[{(e - d).days}, "d"]')
    ask(f"DayCount[{how}, {obj(e)}]", str((e - d).days))
    ask(f'DayCount[{how}, {obj(e)}, "Weekday"]', str(weekdays(d + dt.timedelta(1), e + dt.timedelta(1))))
    ask(f"BusinessDayQ[{how}]", str(d.weekday() < 5))
    m, r = spread(d, e)
    ask(f'DateSpan[{how}, {obj(e)}, {{"Month", "Day"}}]', f'{{Quantity[{m}, "{"month" if m == 1 else "months"}"], Quantity[{r}, "{"day" if r == 1 else "days"}"]}}')
    w = (e - d).days
    ask(f'DateSpan[{how}, {obj(e)}, {{"Week", "Day"}}]', f'{{Quantity[{w // 7}, "{"week" if w // 7 == 1 else "weeks"}"], Quantity[{w % 7}, "{"day" if w % 7 == 1 else "days"}"]}}')
    last = (d.replace(day=1) + later(months=1)) - dt.timedelta(1)
    month = f"{{{obj(d.replace(day=1))}, {obj(last)}}}"
    days = [d.replace(day=i) for i in range(1, last.day + 1)]
    for name, is_it in [("Friday", lambda x: x.weekday() == 4), ("Weekday", lambda x: x.weekday() < 5), ("Weekend", lambda x: x.weekday() > 4)][k % 3:k % 3 + 1]:
        v = [x for x in days if is_it(x)]
        ask(f'DaysOf["{name}", {month}]', "{" + ", ".join(map(obj, v)) + "}")
        ask(f'NthDayOf[-1, "{name}", {month}]', obj(v[-1]))
        ask(f'DayRound[{how}, "{name}"]', obj(next(x for x in (d + dt.timedelta(i) for i in range(9)) if is_it(x))))
    if last.day >= 29 and d.month != 2 and d.year > 999:
        ask(f'DateValidQ["{last.day + 1} {MONTHS[d.month - 1]} {d.year}"]', text("no"))
for y in range(1590, 2400, 9):
    ask(f'FridaysTheThirteenth[{{{obj(dt.date(y, 1, 1))}, {obj(dt.date(y, 12, 31))}}}]', "{" + ", ".join(obj(dt.date(y, m, 13)) for m in range(1, 13) if dt.date(y, m, 13).weekday() == 4) + "}")
ask("LongYears[1900, 2100]", "{" + ", ".join(str(y) for y in range(1900, 2101) if dt.date(y, 12, 28).isocalendar()[1] == 53) + "}")
# Days that are written in another calendar, read back
for _ in range(400):
    d = some(700, 2300)
    h = heb.GregorianDate(d.year, d.month, d.day).to_heb()
    leap = (7 * h.year + 1) % 19 < 7
    ask(f"DateObject[\"{h.day} {'Adar I' if leap and h.month == 12 else HEB[h.month]} {h.year}\"]", obj(d))
    y, m, k = cd.islamic.from_gregorian(d.year, d.month, d.day)
    ask(f'DateObject["{int(k)} {ISL[m - 1]} {y}"]', obj(d))
    y, m, k = cd.julian.from_gregorian(d.year, d.month, d.day)
    ask(f'DateObject["{int(k)} {MONTHS[m - 1]} {y} julian"]', obj(d))
    y, m, k = cd.coptic.from_gregorian(d.year, d.month, d.day)
    ask(f'DateObject["{int(k)} {COP[m - 1]} {y}"]', obj(d))
    d = some(1926, 2123)
    y, m, k = cd.persian.from_gregorian(d.year, d.month, d.day)
    ask(f'DateObject["{int(k)} {PER[m - 1]} {y}"]', obj(d))
# The first day of the year in each calendar, and other feasts, for 50 years and more
for y in range(2000, 2061):
    day_of = lambda t: dt.date(*map(int, t[:3]))
    ask(f'HolidayDate["hebrew new year", {y}]', obj(heb.HebrewDate(y + 3761, 7, 1).to_pydate()))
    ask(f'HolidayDate["passover", {y}]', obj(heb.HebrewDate(y + 3760, 1, 15).to_pydate()))
    ask(f'HolidayDate["sukkot", {y}]', obj(heb.HebrewDate(y + 3761, 7, 15).to_pydate()))
    ask(f'HolidayDate["simchat torah", {y}]', obj(heb.HebrewDate(y + 3761, 7, 23).to_pydate()))
    ask(f'HolidayDate["persian new year", {y}]', obj(day_of(cd.persian.to_gregorian(y - 621, 1, 1))))
    ask(f'HolidayDate["chinese new year", {y}]', obj(lunardate.LunarDate(y, 1, 1).to_solar_date()))
    ask(f'HolidayDate["mid-autumn festival", {y}]', obj(lunardate.LunarDate(y, 8, 15).to_solar_date()))
    ask(f'HolidayDate["dragon boat festival", {y}]', obj(lunardate.LunarDate(y, 5, 5).to_solar_date()))
    ask(f'HolidayDate["coptic new year", {y}]', obj(day_of(cd.coptic.to_gregorian(y - 283, 1, 1))))
    ask(f'HolidayDate["julian new year", {y}]', obj(day_of(cd.julian.to_gregorian(y, 1, 1))))
    ask(f'HolidayDate["indian new year", {y}]', obj(day_of(cd.indian_civil.to_gregorian(y - 78, 1, 1))))
    for name, m, k in [("islamic new year", 1, 1), ("ashura", 1, 10), ("ramadan", 9, 1), ("eid al-fitr", 10, 1), ("eid al-adha", 12, 10)]:
        v = [day_of(cd.islamic.to_gregorian(h, m, k)) for h in range(y - 582, y - 574)]
        v = [x for x in v if x.year == y]
        if v:
            ask(f'HolidayDate["{name}", {y}]', obj(v[0]))
    for name, n in [("ash wednesday", -46), ("good friday", -2), ("ascension day", 39), ("pentecost", 49), ("corpus christi", 60), ("shrove tuesday", -47), ("palm sunday", -7)]:
        ask(f'HolidayDate["{name}", {y}]', obj(easter(y) + dt.timedelta(n)))
# Moments with a zone, an hour around each change of clocks
for n in ["New York", "Berlin", "Sydney", "London", "Santiago", "Lord Howe", "Cairo", "Dublin"]:
    z = zoneinfo.ZoneInfo(zone[n])
    for y in (2025, 2027, 2028, 2031):
        t = dt.datetime(y, 1, 1, tzinfo=dt.timezone.utc)
        while t.year == y:
            t2 = t + dt.timedelta(hours=1)
            if t.astimezone(z).utcoffset() != t2.astimezone(z).utcoffset():
                for h in (-3, -1, 0, 1, 2, 4):
                    here = (t2 + dt.timedelta(hours=h)).astimezone(z).replace(tzinfo=None, fold=0)
                    u = here.replace(tzinfo=z).astimezone(dt.timezone.utc)  # the first of two equal hours
                    ask(f'TimeZoneConvert[DateObject[{{{here.year}, {here.month}, {here.day}, {here.hour}, {here.minute}, 0}}, TimeZone -> "{zone[n]}"], "Tokyo"]', obj(u.astimezone(zoneinfo.ZoneInfo("Asia/Tokyo")).replace(tzinfo=None)))
            t = t2
        for m in range(1, 13):
            noon = dt.datetime(y, m, 15, 12, tzinfo=z)
            ask(f'SummerTimeQ["{n}", {{{y}, {m}, 15}}]', str(bool(noon.dst()) if n != "Dublin" else noon.utcoffset() > dt.timedelta(0)))

wrong, told = 0, set()
for k in range(0, len(asked), 200):
    part = asked[k:k + 200]
    out = subprocess.run([sys.argv[1], "eval"] + [c for c, _ in part], capture_output=True, text=True).stdout.splitlines()
    out = [l for l in out if not l.startswith(" ")]  # without the notes
    for (call, want), got in zip(part, out, strict=True):
        got = re.sub(r"   \[\w+\]$", "", got)
        if got != want and not (want == "never show" and want in got):
            wrong += 1
            if "Union" in call:  # the days that only one of the two has, once for a country
                a, b = (set(re.findall(r"\d{4}, \d+, \d+", t)) for t in (got, want))
                land = call.split('"')[1]
                if land in told:
                    continue
                told.add(land)
                got, want = sorted(a - b), sorted(b - a)
            if wrong < 60:
                print(f"{call}\n    here  {got}\n    there {want}")
print(f"{len(asked)} compared, {wrong} differ")
sys.exit(wrong > 0)
