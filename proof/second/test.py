#!/usr/bin/env python3
"""Runs the second checker over good/, told/ and false/, and compares letter by letter with what FORMAT.md, section 14, promises."""
import pathlib
import re
import sys

sys.path.insert(0, str(pathlib.Path(__file__).parent))
import check  # noqa: E402

HERE = pathlib.Path(__file__).resolve().parent.parent
# section 11: work and units
COUNTS = dict(binomial=(833, 57), cubes=(3863, 377), doubling=(132, 8), falling=(1990, 100), one=(2440, 38), product=(2467, 61),
              quotient=(2249, 66), square=(5150, 25), squares=(977, 44), sum=(2780, 94), work=(5212, 184))


def run():
    start, bad, seen = check.base(), [], 0
    for path in sorted(HERE.glob("*/*.proof")):
        data = path.read_bytes()
        accepted, text, reader = check.check(data, start)
        seen += 1
        where = f"{path.parent.name}/{path.name}"
        if path.parent.name == "false":
            wanted = re.search(rb"REFUSED in line (\d+): ([A-Z]+)", b"\n".join(data.split(b"\n")[:2]))
            wanted = f"REFUSED in line {wanted[1].decode()}: {wanted[2].decode()}"
            ok = not accepted and (text + " ").startswith(wanted + " ")
        else:
            wanted = path.with_suffix(".said").read_text()
            ok = accepted and text == wanted
            if ok and path.parent.name == "good" and path.stem in COUNTS and (reader.work, reader.units) != COUNTS[path.stem]:
                ok, text, wanted = False, f"work {reader.work}, units {reader.units}", COUNTS[path.stem]
        if not ok:
            bad.append(f"{where}\n  wanted: {wanted}\n  got:    {text}")
    print("\n".join(bad))
    print(f"{seen} files, {len(bad)} wrong")
    return bool(bad)


if __name__ == "__main__":
    sys.exit(check.deep(run))
