#!/usr/bin/env python3
"""Tries the first question of the door on random statements, in a world small enough to work everything out.

    python3 -I door.py SEED HOWMANY

The numbers are 0 to 4 with 5 = 0, so `all` and `some` can be tried out. Two readings differ wherever the axioms leave it open: 1/0,
powers with an exponent that is not natural (0, 1 and 2 are, here), and `the` where there is none or more than one. Wherever all that
`asks` wants is true in both, the statement must have the same truth value in both. FORMAT.md, section 9; proved in lean/Independent.lean
for the list as it is written there, and tried here for the list as check.py makes it.
"""
import itertools
import pathlib
import random
import sys

HERE = pathlib.Path(__file__).resolve().parent
sys.path[:0] = [str(HERE), str(HERE.parent / "lean")]
import check  # noqa: E402
import wild  # noqa: E402

P = 5
WORLD = {"num": tuple(range(P)), "bool": (False, True)}


def things(k):
    """All values of a kind. A function is the row of its values."""
    if k not in WORLD:
        if k not in (("num", "bool"), ("bool", "bool"), ("bool", "num")):
            raise TooMany
        WORLD[k] = tuple(itertools.product(things(k[1]), repeat=len(things(k[0]))))
    return WORLD[k]


class TooMany(Exception):
    pass


def any_value(k, rnd):
    return rnd.choice(WORLD[k]) if k in WORLD else tuple(any_value(k[1], rnd) for _ in things(k[0]))


class Reading:
    def __init__(self, second, letters, above):
        self.second, self.letters, self.above = second, letters, above

    def the(self, k, holds):
        which = [v for v, h in zip(things(k), holds) if h] or list(things(k))
        return which[-1 if self.second else 0]

    def power(self, b, e):
        return pow(b, e) % P if e <= 2 else (b + e if self.second else 3)

    def curry(self, w, kind):
        """The value of a word alone, tabulated."""
        return tuple(self.word(w, (a,), kind[1]) if check.TAKES[w] == 1 else
                     tuple(self.word(w, (a, b), kind[1][1]) for b in things(kind[1][0])) for a in things(kind[0]))

    def word(self, w, a, kind):
        if w == "the":
            return self.the(kind, a[0])
        x, y = a[0], a[-1]
        return {"=>": lambda: not x or y, "&": lambda: x and y, "|": lambda: x or y, "~": lambda: not x, "=": lambda: x == y,
                "all": lambda: all(x), "some": lambda: any(x), "+": lambda: (x + y) % P, "*": lambda: x * y % P,
                "^": lambda: self.power(x, y) % P, "inv": lambda: pow(x, P - 2, P) if x else 4 * self.second,
                "Pos": lambda: x in self.above, "Real": lambda: x == 0 or x in self.above or -x % P in self.above, "Nat": lambda: x <= 2,
                "<": lambda: (y - x) % P in self.above, "<=": lambda: x == y or (y - x) % P in self.above}[w]()

    def of(self, t, around=()):
        if t.tag == "B":
            return around[t.a]
        if t.tag == "N":
            return t.a * pow(t.b, P - 2, P) % P
        if t.tag == "L" or t.words and t.tag == "W":
            return self.letters[t]
        if t.tag == "F":
            return tuple(self.of(t.a, (v, *around)) for v in things(t.kind[0]))
        w, a = check.core(t)
        if w:
            return self.word(w, [self.of(x, around) for x in a], t.kind)
        if t.tag == "W":
            return {"False": False, "i": 2}[t.a] if check.TAKES[t.a] == 0 else self.curry(t.a, t.kind)
        return self.of(t.a, around)[things(t.a.kind[0]).index(self.of(t.b, around))]


def main():
    rnd, base = random.Random(int(sys.argv[1])), check.base()
    wild.KINDS[:] = ["num", "bool", ("num", "num"), ("num", "bool"), ("bool", "bool"), ("num", ("num", "num"))]
    asked = same = differ = 0
    for n in range(int(sys.argv[2])):
        if n % 200 == 0:
            w = wild.Wild(rnd.random(), base)
        try:
            t = w.reader.expr(check.parts_of(b"(x " + w.some("bool", 5).encode() + b")")[0][1])
        except check.Fault:
            continue
        t = w.reader.open(t)
        w.reader.work = 0
        wanted = check.asks(t, set())
        if not t.risk:
            continue
        letters = {x: any_value(x.kind, rnd) for p in (t, *wanted) for x in p.free}
        for what, x in w.reader.names.values():
            if what == "word" and x.a not in w.reader.defs:
                letters[x] = any_value(x.kind, rnd)
        above = set(rnd.sample(range(1, P), 2))
        m, k = Reading(False, letters, above), Reading(True, letters, above)
        try:
            a, b = m.of(t), k.of(t)
            passes = all(m.of(p) and k.of(p) for p in wanted)
        except TooMany:
            continue
        asked += 1
        if passes:
            same += 1
            if a != b:
                print("the door lets this through:", check.Said(w.reader, [], t).text(t))
                return 1
        differ += a != b
    print(f"{asked} statements with 1/x, a power, an order or `the`: {same} pass and have one truth value; {differ} of the others change from one reading to the other")
    return 0


if __name__ == "__main__":
    sys.exit(check.deep(main))
