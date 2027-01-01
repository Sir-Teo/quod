"""Adds every single payment up in fractions and compares with the formulas of the area.

    python3 areas/prices/tools/payments.py target/debug/quod-all
"""
import random, re, subprocess, sys
from fractions import Fraction as F

R = random.Random(11)
asked = []
def q(x):
    return str(F(x))
def cents(x):  # half a cent goes up, as with money
    return F((x * 100 + F(1, 2)).__floor__(), 100)
def ask(call, want):
    asked.append((call, want))
for _ in range(150):
    p, n, r, t = R.randint(1, 900), R.randint(1, 9), F(R.randint(1, 30), 100), R.randint(-4, 12)
    at = lambda v, k: v * (1 + r) ** (t - k)
    ask(f"TimeValue[{p}, {q(r)}, {t}]", q(at(F(p), 0)))
    ask(f"TimeValue[Annuity[{p}, {n}], {q(r)}, {t}]", q(sum(at(F(p), k) for k in range(1, n + 1))))
    ask(f"TimeValue[AnnuityDue[{p}, {n}], {q(r)}, {t}]", q(sum(at(F(p), k) for k in range(n))))
    flow = [R.randint(-500, 500) for _ in range(R.randint(2, 6))]
    ask(f"TimeValue[Cashflow[{{{', '.join(map(str, flow))}}}], {q(r)}, {t}]", q(sum(at(F(v), k) for k, v in enumerate(flow))))
    ask(f"EffectiveInterest[{q(r)}, 1/{n}]", q((1 + r / n) ** n - 1))
for _ in range(60):
    loan, rate, years = R.randint(10, 4000) * 100, F(R.randint(0, 90), 10), R.randint(2, 30)
    after, m = R.randint(1, years), rate / 1200
    # The payment for which nothing is left: what is owed falls in a straight line with it
    def left(pay, months):
        owed = F(loan)
        for _ in range(months):
            owed = owed * (1 + m) - pay
        return owed
    a, b = left(F(0), 12 * years), left(F(1), 12 * years)
    pay = a / (a - b)
    owed = left(pay, 12 * after)
    back = loan - owed
    ask(f'LoanBalance[{loan}, Quantity[{q(rate)}, "%"], {years}, {after}]', "{" + ", ".join(f'"{n}" -> {q(cents(v))}' for n, v in [("still owed", owed), ("paid back", back), ("interest paid until then", 12 * after * pay - back), ("a month", pay)]) + "}")
    saved, each = F(0), R.randint(10, 900)
    for _ in range(12 * years):
        saved = saved * (1 + m) + each
    ask(f'MonthlySaving[{each}, {years}, Quantity[{q(rate)}, "%"]]', "{" + ", ".join(f'"{n}" -> {q(cents(v))}' for n, v in [("in the end", saved), ("paid in", 12 * years * each), ("interest", saved - 12 * years * each)]) + "}")
wrong = 0
for k in range(0, len(asked), 100):
    part = asked[k:k + 100]
    out = [l for l in subprocess.run([sys.argv[1], "eval"] + [c for c, _ in part], capture_output=True, text=True).stdout.splitlines() if not l.startswith(" ")]
    for (call, want), got in zip(part, out, strict=True):
        got = re.sub(r"   \[\w+\]$", "", got)
        if got != want:
            wrong += 1
            if wrong < 20:
                print(f"{call}\n    here  {got}\n    there {want}")
print(f"{len(asked)} compared, {wrong} differ")
sys.exit(wrong > 0)
