#!/usr/bin/env python3
"""Damages good files at random and lets both checkers judge them. They must agree letter by letter.

    cargo build --release -p quod-proof
    python3 -I proof/damage.py target/release/quod-proof HOW_MANY SEED [FILE ...]

Without FILE the files of good/ and told/ are taken. New sentences are printed once, so that a person can read whether they are true.
NO ANSWER of either checker says nothing about the file and is counted apart."""
import collections
import pathlib
import random
import re
import subprocess
import sys
import tempfile

HERE = pathlib.Path(__file__).resolve().parent
sys.path.insert(0, str(HERE / "second"))
import check  # noqa: E402

COMMON = "0 1 2 -1 3 1/2 + * ^ = => & | ~ < <= all some the fun inv False Pos Real Nat i".split()
AT_ONCE = 500


def damaged(text, rnd):
    kind = rnd.randrange(10)
    lines = text.split("\n")
    if kind < 2:
        a, b = rnd.randrange(1, len(lines)), rnd.randrange(1, len(lines))
        if kind == 0:
            del lines[a]
        else:
            lines[a], lines[b] = lines[b], lines[a]
        return "\n".join(lines)
    parts = re.findall(r'"[^"]*"|#[^\n]*|[ ()\n]|[^ ()\n"#]+', text)
    places = [n for n, p in enumerate(parts) if p.strip() and p[0] != "#"]
    words = COMMON if kind == 3 else sorted({parts[n] for n in places})
    parts[rnd.choice(places)] = "" if kind == 2 else rnd.choice(words)
    return "".join(parts)


def answer(accepted, text):
    """The part of an answer on which checkers have to agree: everything, or line and word of a refusal."""
    return text if accepted else re.match(r"REFUSED in line \d+", text)[0] if text.startswith("REFUSED") else "NO ANSWER"


def main():
    program, count, seed = sys.argv[1], int(sys.argv[2]), int(sys.argv[3])
    files = [pathlib.Path(f) for f in sys.argv[4:]] or sorted([*HERE.glob("good/*.proof"), *HERE.glob("told/*.proof")])
    texts, rnd, start = [f.read_text() for f in files], random.Random(seed), check.base()
    known = {t.split("  ")[0] for t in (check.check(t.encode(), start)[1].split("\n  ")[0] for t in texts)}
    tally, new, differ = collections.Counter(), set(known), 0
    with tempfile.TemporaryDirectory() as folder:
        for first in range(0, count, AT_ONCE):
            batch = []
            for n in range(min(AT_ONCE, count - first)):
                path = pathlib.Path(folder) / f"{n}.proof"
                batch.append((path, damaged(texts[(first + n) % len(texts)], rnd)))
                path.write_text(batch[-1][1])
            out = subprocess.run([program, *(str(p) for p, _ in batch)], capture_output=True, text=True, check=False).stdout
            told = re.split(r"^== .*\n", out, flags=re.M)[1:]
            assert len(told) == len(batch), "the first checker did not answer every file"
            for (_, text), one in zip(batch, told):
                accepted, two, _ = check.check(text.encode(), start)
                a, b = answer(not re.match("REFUSED|NO ANSWER", one), one), answer(accepted, two)
                if "NO ANSWER" in (a, b):
                    tally["no answer of one"] += 1
                elif a != b:
                    differ += 1
                    print(f"DIFFERENT\n--- first\n{one}--- second\n{two}\n--- file\n{text}")
                tally["accepted" if accepted else "refused"] += 1
                said = two.split("\n  ")[0]
                if accepted and said not in new:
                    new.add(said)
                    print(f"NEW  {said}\n")
    print(f"{count} files: {dict(tally)}, {differ} judged differently, {len(new) - len(known)} new sentences")
    return differ > 0


if __name__ == "__main__":
    sys.exit(check.deep(main))
