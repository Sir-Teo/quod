#!/usr/bin/env python3
"""Pack crates/quod-facts/data/*.tsv into facts.pack, latest.pack, cities.pack and history.pack. The first is
always in the program; the web page fetches the others when a question needs them.

  python3 -I scripts/facts/pack.py crates/quod-facts/data

Standard library only; a few seconds. The reader is crates/quod-facts/src/pack.rs
and must do exactly the same integer steps. `cargo test -p quod-facts` unpacks
the result and compares it with the tables line by line.

Text is compressed with DEFLATE (RFC 1951). A stronger method, which mixed the
guesses of eight context models for every bit, saved 34 KB of the download and
took a hundred times as long to unpack: 0.2 s of a fast machine for the table of
cities. Whoever changes that table also runs `cargo run -p quod-facts --example
marks`. Yearly histories are coded as differences from a trend, with a binary
arithmetic coder: I. Witten, R. Neal, J. Cleary, "Arithmetic Coding for Data
Compression", 1987.
"""
import struct, sys, zlib
from decimal import Decimal as D

M32 = 0xFFFFFFFF


class Coder:
    def __init__(self):
        self.lo, self.hi, self.out = 0, M32, bytearray()

    def bit(self, bit, p):
        """p: chance of a 1, 1..65535 of 65536"""
        m = self.lo + ((self.hi - self.lo) >> 16) * p + ((((self.hi - self.lo) & 0xFFFF) * p) >> 16)
        if bit: self.hi = m
        else: self.lo = m + 1
        while (self.lo ^ self.hi) >> 24 == 0:
            self.out.append(self.hi >> 24)
            self.lo = (self.lo << 8) & M32
            self.hi = ((self.hi << 8) & M32) | 255

    def done(self):
        self.out += struct.pack(">I", self.lo + 1 if self.lo < M32 else self.lo)
        return bytes(self.out)


def text(data):
    c = zlib.compressobj(9, zlib.DEFLATED, -15, 9)
    return c.compress(data) + c.flush()


class Numbers(Coder):
    """integers with adaptive bit models, named by small context numbers"""

    def __init__(self):
        super().__init__()
        self.m = {}

    def b(self, ctx, bit):
        p = self.m.get(ctx, 32768)
        self.bit(bit, max(64, min(65472, p)))
        self.m[ctx] = p + ((65535 - p) >> 5) if bit else p - (p >> 5)

    def uint(self, ctx, v):
        k = v.bit_length()
        for i in range(k): self.b(ctx * 4096 + i, 1)
        self.b(ctx * 4096 + k, 0)
        for i in range(k - 2, -1, -1):
            self.b(ctx * 4096 + 64 + k * 64 + i if i >= k - 3 else 1 << 30, v >> i & 1)
        return k


def divr(a, b):
    """nearest integer, halves up"""
    return (2 * a + b) // (2 * b)


def history(rows, isos):
    """Ten thousandth fixed point; each value is m * 10^q with q chosen by its size."""
    best = []
    for code, sig, emin in rows["indicators"]:
        tries = []
        for trend in range(3):
            c = Numbers()
            one_indicator(c, rows[code], isos, sig, emin, trend)
            tries.append((len(c.out), trend))
        best.append(min(tries)[1])
    c = Numbers()
    c.uint(0, len(best))
    for (code, sig, emin), t in zip(rows["indicators"], best):
        c.uint(0, len(code))
        for ch in code: c.uint(0, ord(ch))
        c.uint(0, sig); c.uint(0, -emin); c.uint(0, t)
        one_indicator(c, rows[code], isos, sig, emin, t)
    return c.done(), best


def exponent(v, sig, emin):
    e = len(str(abs(v))) - 1 - 2 - sig + 1 if v else emin
    return max(e, emin)


def one_indicator(c, series, isos, sig, emin, trend):
    base = 1000 * (1 + sig * 10 + trend)
    for iso in isos:
        s = series.get(iso)
        c.b(1, 1 if s else 0)
        if not s: continue
        first, vals = s
        c.uint(2, first - 1960); c.uint(2, len(vals))
        p1 = p2 = None
        lastk, q0, had = 0, emin, 1
        for x in vals:
            c.b(10 + had, 1 if x is not None else 0)
            had = 1 if x is not None else 0
            if x is None: continue
            q = exponent(x, sig, emin)
            dq = q - q0
            c.b(20, 0 if dq == 0 else 1)
            if dq:
                c.b(21, 1 if dq > 0 else 0); c.uint(22, abs(dq) - 1)
            q0 = q
            u = 10 ** (q + 2)
            assert x % u == 0, (iso, x, q)
            pred = 0 if p1 is None else p1 if p2 is None or trend == 0 else p1 + (p1 - p2) * trend // 2
            r = x // u - divr(pred, u)
            k = c.uint(base + min(lastk, 12), abs(r))
            if r: c.b(base + 20, 1 if r < 0 else 0)
            lastk = k if p1 is not None else 3
            p2, p1 = p1, x


def main(d):
    read = lambda n: open(f"{d}/{n}.tsv", encoding="utf-8").read()
    body = lambda n: "".join(l + "\n" for l in read(n).split("\n") if l and l[0] != "#")
    isos = [l.split("\t")[0] for l in body("countries").split("\n") if l]
    # latest values: one line per indicator, one cell per country in table order
    lat = {}
    for l in body("latest").split("\n"):
        if l:
            i, iso, y, v = l.split("\t")
            lat.setdefault(i, {})[iso] = (int(y), v)
    lines = []
    for i, s in lat.items():
        top = max(y for y, _ in s.values())
        # one country per line, so the column model can compare neighbours
        lines.append(f"{i}\t{top}\n" + "".join((s[c][1] + (f"@{top - s[c][0]}" if s[c][0] != top else "") if c in s else "") + "\n" for c in isos))
    hist, conf = {"indicators": []}, {}
    for l in body("history").split("\n"):
        if not l: continue
        i, iso, first, vals = l.split("\t")
        hist.setdefault(i, {})[iso] = (int(first), [None if v == "." else int(D(v) * 100) for v in vals.split(" ")])
    import re
    src = open(__file__.replace("pack.py", "build_tsv.py")).read()
    for code, sig, emin in re.findall(r'\("([A-Z0-9.]+)", (\d+), (-?\d+)\)', src):
        if int(sig): hist["indicators"].append((code, int(sig), int(emin)))
    h, trends = history(hist, isos)
    names = ("constants", "elements", "planets", "countries", "cities")
    secs = [text(body(n).encode()) for n in names]
    raws = [len(body(n).encode()) for n in names]
    t = "".join(lines).encode()
    secs.append(text(t)); raws.append(len(t))
    secs.append(h); raws.append(0)
    for name, which in (("facts", (0, 1, 2, 3)), ("latest", (5,)), ("cities", (4,)), ("history", (6,))):
        out = b"QFACT2" + bytes([len(which)])
        for k in which: out += struct.pack("<II", len(secs[k]), raws[k])
        out += b"".join(secs[k] for k in which)
        open(f"{d}/{name}.pack", "wb").write(out)
        print(name, [(raws[k], len(secs[k])) for k in which], len(out))
    print("trends", trends)


main(sys.argv[1])
