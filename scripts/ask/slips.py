"""Words that exist and are one slip away from a word of the readers: "friction" is no misspelt "fraction".

    python3 scripts/ask/slips.py        writes crates/quod-ask/data/slips.txt again

A word that is not in this list and has only one known word near it can be nothing but a slip (crates/quod-ask/src/words.rs, `sure`).
Needed after a change to KNOWN in words.rs; a test says so. The words come from the tables of areas/words (SCOWL and the CMU
Pronouncing Dictionary, which has many family names) and the towns of crates/quod-facts.
"""
import re, zlib
from collections import defaultdict
from pathlib import Path

ROOT = Path(__file__).resolve().parents[2]


def unpacked(name):
    return zlib.decompress((ROOT / "areas/words/src" / name).read_bytes()[4:], -15).decode("utf8", "ignore").split("\n")


def rows(name):
    return [l.split("\t") for l in (ROOT / "crates/quod-facts/data" / name).read_text(encoding="utf8").split("\n") if l and l[0] not in "#="]


def slips(a, b):
    d = [[i + j if i * j == 0 else 0 for j in range(len(b) + 1)] for i in range(len(a) + 1)]
    for i in range(1, len(a) + 1):
        for j in range(1, len(b) + 1):
            v = min(d[i - 1][j] + 1, d[i][j - 1] + 1, d[i - 1][j - 1] + (a[i - 1] != b[j - 1]))
            if i > 1 and j > 1 and a[i - 1] == b[j - 2] and a[i - 2] == b[j - 1]:
                v = min(v, d[i - 2][j - 2] + 1)
            d[i][j] = v
    return d[-1][-1]


text = re.search(r'const KNOWN: &str = "(.*?)";', (ROOT / "crates/quod-ask/src/words.rs").read_text(encoding="utf8"), re.S).group(1)
names = [r[2].lower() for r in rows("countries.tsv")] + [max(r[:4], key=len).lower() for r in rows("elements.tsv")]
known = set(text.split()) | {n for n in names if len(n) > 3 and n.isalpha()}
words = {re.sub(r"\d+$", "", l).lower() for l in unpacked("list.deflate")}
words |= {re.sub(r"\(\d\)|'s$", "", l.split(" ")[0]) for l in unpacked("sounds.deflate")} | {r[0].lower() for r in rows("towns.txt")}
near = defaultdict(list)
for k in known:
    near[k[0], len(k)].append(k)


def meets(w):
    most = 1 if len(w) < 8 else 2
    return any(slips(w, k) <= most for f in {w[0], w[1]} for n in range(len(w) - most, len(w) + most + 1) for k in near.get((f, n), ()) if k[0] == w[0] or k[:2] == w[1] + w[0])


found = sorted(w for w in words if len(w) > 4 and w.isascii() and w.isalpha() and w not in known and meets(w))
check = 0
for c in text.encode():
    check = (check * 31 + c) % 1_000_003
(ROOT / "crates/quod-ask/data/slips.txt").write_text(f"{check}\n" + " ".join(found) + "\n", encoding="utf8")
print(len(found), "words")
