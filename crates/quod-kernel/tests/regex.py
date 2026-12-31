"""Writes regex.tsv: random regular expressions and texts with what `re` of Python finds in them.

Each line is the pattern, the text, and the matches; a match is `from-to` for the whole and for each group, `.` for a group
without a match. The next search begins at the end of a match, and one further after an empty match.
Run: python3 regex.py > regex.tsv
"""
import random
import re

R = random.Random(12)


def atom(deep):
    k = R.random()
    if k < 0.42 or deep > 2:
        return R.choice("aabbc1")
    if k < 0.60:
        return R.choice([".", "[ab]", "[^a]", r"\d", r"\w", r"\W", "[b-c1]", r"\s"])
    if k < 0.72:
        return "(" + choice(deep + 1) + ")"
    if k < 0.78:
        return "(?:" + choice(deep + 1) + ")"
    if k < 0.84:
        return R.choice(["(?=", "(?!"]) + choice(deep + 1) + ")"
    if k < 0.90:
        return R.choice(["(?<=", "(?<!"]) + "".join(R.choice(["a", "b", ".", "[bc]", r"\d", "(?:a|b)"]) for _ in range(R.randint(1, 2))) + ")"
    if k < 0.93:
        return "(?>" + choice(deep + 1) + ")"
    if k < 0.96:
        return r"\1"
    return R.choice(["^", "$", r"\b", r"\B"])


def piece(deep):
    a = atom(deep)
    if a[:3] in ("(?=", "(?!", "(?<") or a in ("^", "$", r"\b", r"\B"):
        return a
    return a + R.choice(["", "", "", "", "*", "+", "?", "*?", "+?", "??", "{2}", "{1,2}", "{0,2}?", "*+", "++", "?+"])


def choice(deep):
    return "|".join("".join(piece(deep) for _ in range(R.randint(1, 4 - deep))) for _ in range(R.choice([1, 1, 1, 2])))


def found(p, t):
    out, k = [], 0
    while k <= len(t):
        m = p.search(t, k)
        if not m:
            break
        out.append(" ".join("." if m.start(g) < 0 else f"{m.start(g)}-{m.end(g)}" for g in range(p.groups + 1)))
        k = m.end() + (m.end() == m.start())
    return ";".join(out)


print("# pattern, text, matches: see regex.py")
n, seen = 0, set()
while n < 400:
    s = choice(0)
    t = "".join(R.choice("aaabbbc1 ") for _ in range(R.randint(1, 12)))
    try:
        p = re.compile(s)
    except re.error:
        continue
    r = found(p, t)
    # Three of four have a match, and no pattern comes twice
    if s in seen or not r and R.random() < 0.8:
        continue
    seen.add(s)
    print(s, t, r, sep="\t")
    n += 1
