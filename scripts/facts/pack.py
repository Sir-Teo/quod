#!/usr/bin/env python3
"""Pack crates/quod-facts/data/*.tsv into facts.pack, the file built into the program.

  python3 -I scripts/facts/pack.py crates/quod-facts/data

Standard library only; about half a minute. The reader is crates/quod-facts/src/pack.rs
and must do exactly the same integer steps. `cargo test -p quod-facts` unpacks
the result and compares it with the tables line by line.

Text is compressed one bit at a time: several context models (the last 1 to 5
bytes, the current word, the column) each guess the next bit, a small online
logistic mixer combines the guesses, and a binary arithmetic coder spends
-log2(p) bits. Method: M. Mahoney, "Adaptive Weighing of Context Models for
Lossless Data Compression", 2005; I. Witten, R. Neal, J. Cleary, "Arithmetic
Coding for Data Compression", 1987. Yearly histories are coded as differences
from a trend, with the same coder.
"""
import math, struct, sys
from decimal import Decimal as D

M32 = 0xFFFFFFFF
SQ = [round(4096 / (1 + math.exp(-i / 2))) for i in range(-16, 17)]  # spelled out in pack.rs


def squash(d):
    """4096 / (1 + e^(-d/256)) by table and straight lines"""
    d = max(-2047, min(2047, d)) + 2048
    i, f = d >> 7, d & 127
    return (SQ[i] * (128 - f) + SQ[i + 1] * f + 64) >> 7


STRETCH, k = [0] * 4096, 0
for x in range(-2047, 2048):
    v = squash(x)
    for i in range(k, min(v + 1, 4096)): STRETCH[i] = x
    k = max(k, v + 1)
for i in range(k, 4096): STRETCH[i] = 2047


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


BITS, N = 17, 8


def text(data):
    p, n = [32768] * (1 << BITS), bytearray(1 << BITS)
    w = [[(1 << 16) * 3 // 10] * N for _ in range(256)]
    c = Coder()
    last, word, col, c0, above, line = 0, 0, 0, 1, b"", bytearray()
    for byte in data:
        up = above[len(line)] if len(line) < len(above) else 0
        ctx = [0, last & 0xFF, last & 0xFFFF, last & 0xFFFFFF, last & M32, word, col * 256 + (last & 0xFF), up * 65536 + (last & 0xFF) * 256 + col]
        h = [((x * 0x9E3779B1 + i * 0x632BE5AB) & M32) for i, x in enumerate(ctx)]
        c0 = 1
        for s in range(7, -1, -1):
            b = byte >> s & 1
            idx = [(((x ^ (c0 * 0x2545F491 & M32)) * 0x9E3779B1) & M32) >> (32 - BITS) for x in h]
            st = [STRETCH[p[i] >> 4] if n[i] else 0 for i in idx]
            ww = w[c0]
            pr = squash(sum(x * y for x, y in zip(st, ww)) >> 16)
            c.bit(b, max(16, min(65520, pr * 16 + 8)))
            err = (b << 12) - pr
            for i in range(N): ww[i] += (st[i] * err * 6 + 512) >> 10
            for i in idx:
                if b: p[i] += (65535 - p[i]) // (n[i] + 2)
                else: p[i] -= p[i] // (n[i] + 2)
                if n[i] < 40: n[i] += 1
            c0 = c0 * 2 + b
        last = (last << 8 | byte) & M32
        word = (word * 0x2F0B4C47 + byte + 1) & M32 if byte > 47 else 0
        if byte == 9: col += 1
        if byte == 10: col, above, line = 0, bytes(line), bytearray()
        else: line.append(byte)
    return c.done()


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
    names = ("constants", "elements", "substances", "planets", "countries", "cities")
    secs = [text(body(n).encode()) for n in names]
    raws = [len(body(n).encode()) for n in names]
    t = "".join(lines).encode()
    secs.append(text(t)); raws.append(len(t))
    secs.append(h); raws.append(0)
    out = b"QFACT1" + bytes([len(secs)])
    for s, r in zip(secs, raws): out += struct.pack("<II", len(s), r)
    out += b"".join(secs)
    open(f"{d}/facts.pack", "wb").write(out)
    print("sections", [(r, len(s)) for r, s in zip(raws, secs)], "trends", trends, "total", len(out))


main(sys.argv[1])
