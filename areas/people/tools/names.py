#!/usr/bin/env python3
"""Makes src/first.txt, src/last.txt and src/years.txt: how many people have a name.

    names.py Names2020_FirstNames_Sex.xlsx Names2020_LastNames_RaceHispanic.xlsx babynames.rda

The first two come from https://www2.census.gov/topics/genealogy/2020surnames/ (US Census Bureau, public domain), the third
from the package babynames 1.0.1 on CRAN (CC0), which has the names of the US Social Security Administration up to 2017.
"""
import collections, lzma, pathlib, struct, sys, zipfile
from array import array
from xml.etree import ElementTree

SRC = pathlib.Path(__file__).resolve().parent.parent / "src"
LEAST_FIRST, LEAST_LAST = 400, 1000
TOP = 250  # a name that was once among so many of a year gets its years


def rows(path):
    z, n = zipfile.ZipFile(path), "{http://schemas.openxmlformats.org/spreadsheetml/2006/main}"
    shared = [""] if "xl/sharedStrings.xml" not in z.namelist() else ["".join(t.text or "" for t in s.iter(n + "t")) for s in ElementTree.parse(z.open("xl/sharedStrings.xml")).getroot()]
    for _, r in ElementTree.iterparse(z.open("xl/worksheets/sheet1.xml")):
        if r.tag == n + "row":
            v = []
            for c in r:
                x = c.find(n + "v")
                v.append("".join(t.text or "" for t in c.iter(n + "t")) if x is None else shared[int(x.text)] if c.get("t") == "s" else x.text)
            yield v
            r.clear()


def rda(path):
    """The columns of the one data frame in the file: the serialised form of R, version 2, big endian."""
    d, at, seen = lzma.decompress(open(path, "rb").read()), 19, []
    assert d[:7] == b"RDX2\nX\n"

    def number():
        nonlocal at
        at += 4
        return struct.unpack_from(">i", d, at - 4)[0]

    def text():
        nonlocal at
        number()
        n = number()
        at += max(n, 0)
        return sys.intern(d[at - n:at].decode()) if n >= 0 else None

    def item():
        nonlocal at
        flags = number()
        kind = flags & 255
        if kind == 255:
            return seen[(flags >> 8) - 1]
        if kind == 1:
            seen.append(text())
            return seen[-1]
        if kind == 2:
            v = []
            while kind == 2:
                if flags & 0x200:
                    item()
                name = item() if flags & 0x400 else None
                v.append((name, item()))
                flags = number()
                kind = flags & 255
            return v
        if kind in (10, 13, 14):
            n, (code, size) = number(), ("d", 8) if kind == 14 else ("i", 4)
            v = array(code)
            v.frombytes(d[at:at + size * n])
            v.byteswap()
            at += size * n
        elif kind == 16:
            v = [text() for _ in range(number())]
        elif kind == 19:
            v = [item() for _ in range(number())]
        else:
            assert kind == 254, kind
            return None
        if flags & 0x200:
            item()
        return v

    return item()[0][1]


def everybody(path, columns):
    """All people of a table: those with a listed name, and its last row "ALL OTHER NAMES", which has no rank and so one cell fewer."""
    v = [r for r in rows(path) if len(r) > 5 and (r[0] == "ALL OTHER NAMES" or r[1].isdigit() and r[2].isdigit())]
    assert sum(r[0] == "ALL OTHER NAMES" for r in v) == 1
    return [sum(int(r[k - (r[0] == "ALL OTHER NAMES")]) for r in v) for k in columns]


def main():
    first = [(r[0], int(r[5]), int(r[6])) for r in rows(sys.argv[1]) if len(r) == 7 and r[1].isdigit() and r[0] != "ALL OTHER NAMES" and int(r[1]) < 10 ** 6 and r[2].isdigit()]
    sums = everybody(sys.argv[1], (5, 6))
    first = [r for r in first if r[1] + r[2] >= LEAST_FIRST]
    (SRC / "first.txt").write_text(f"= {sums[0]} {sums[1]}\n" + "".join(f"{n.lower()} {m} {f}\n" for n, m, f in first))
    last = [(r[0], int(r[2])) for r in rows(sys.argv[2]) if len(r) > 6 and r[1].isdigit() and r[2].isdigit() and r[0] != "ALL OTHER NAMES"]
    last = [r for r in last if r[1] >= LEAST_LAST]
    assert last == sorted(last, key=lambda r: -r[1])
    (SRC / "last.txt").write_text(f"= {everybody(sys.argv[2], [2])[0]}\n" + "".join(f"{n.lower()} {k}\n" for n, k in last))
    year, sex, name, count, share = rda(sys.argv[3])
    by, born = collections.defaultdict(dict), collections.defaultdict(list)
    for y, s, n, c, p in zip(year, sex, name, count, share):
        by[s, n][int(y)] = c
        if c > 1000:
            born[s, int(y)].append(c / p)
    keep = set()
    for s in "FM":
        for y in range(1880, 2018):
            v = sorted((-c[y], n) for (t, n), c in by.items() if t == s and y in c)
            keep |= {(s, n) for _, n in v[:TOP]}
    # So many children of each sex have a number of the Social Security, by year: a count and its share give it
    out = [f"{s} {' '.join(str(round(sum(born[s, y]) / len(born[s, y]))) for y in range(1880, 2018))}\n" for s in "FM"]
    for s, n in sorted(keep, key=lambda k: -sum(by[k].values())):
        c = by[s, n]
        y = min(c)
        out.append(f"{n} {s} {y} {' '.join(str(c.get(k, '')) for k in range(y, max(c) + 1))}\n")
    (SRC / "years.txt").write_text("".join(out))
    print(len(first), len(last), len(keep))


main()
