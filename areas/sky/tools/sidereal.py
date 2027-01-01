"""Compares the local sidereal time with astropy (pip install astropy) for random places and moments.

    python areas/sky/tools/sidereal.py target/debug/quod-all
"""
import random, re, subprocess, sys
from astropy.time import Time
from astropy.utils import iers
iers.conf.auto_download, iers.conf.iers_degraded_accuracy = False, "ignore"
R, asked, want = random.Random(3), [], []
for _ in range(200):
    lon, y, m, d, h, s = R.randint(-179, 179), R.randint(1950, 2049), R.randint(1, 12), R.randint(1, 28), R.randint(0, 23), R.randint(0, 59)
    want.append(Time(f"{y}-{m:02}-{d:02}T{h:02}:{s:02}:00", scale="ut1").sidereal_time("apparent", lon).hour)
    asked.append(f"SiderealTime[{{50, {lon}}}, DateObject[{{{y}, {m}, {d}, {h}, {s}, 0}}]]")
out = [l for l in subprocess.run([sys.argv[1], "eval"] + asked, capture_output=True, text=True).stdout.splitlines() if not l.startswith(" ")]
far = 0
for got, x in zip(out, want, strict=True):
    h, m, s = map(int, re.findall(r"\d+", got)[:3])
    far = max(far, abs((h + m / 60 + s / 3600 - x + 12) % 24 - 12) * 3600)
print(f"{len(asked)} compared, {far:.2f} seconds apart at most")
sys.exit(far > 0.6)
