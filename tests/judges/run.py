#!/usr/bin/env python3
"""Ask Quod and other programs the same questions and compare the answers.

  run.py [field|all] [seed] [count]
  run.py algebra 3 200            200 cases of each kind the field has, from seed 3
  run.py example 1 20 --teeth     also spoil each agreed answer and see that it is caught

  --tsv FILE     where everything except "agree" goes (otherwise out/<field>-<seed>.tsv)
  --all          write the agreed cases too, to read how Quod understood them
  --only TEXT    only cases with this in the tag
  --jobs N       processes, 1 unless given
  --quod FILE    the program to test
Ends with 1 if there is a "disagree".
"""
import argparse, collections, importlib, itertools, multiprocessing, os, random, sys, time

HERE = os.path.dirname(os.path.abspath(__file__))
sys.path.insert(0, HERE)
from frame.cases import VERDICTS, mutants, settle, weigh  # noqa: E402
from frame.drivers import close_all  # noqa: E402
from frame.quod import Quod  # noqa: E402
from frame.values import show  # noqa: E402

COLUMNS = ('verdict', 'field', 'tag', 'grade', 'question', 'read as', 'quod', 'judges', 'why', 'conditions')

def fields():
    return sorted(f[:-3] for f in os.listdir(os.path.join(HERE, 'fields')) if f.endswith('.py') and not f.startswith('_'))

def cases(field, seed, count, only):
    for i, c in enumerate(importlib.import_module('fields.' + field).cases(random.Random(f'{field} {seed}'), count)):
        if only in c.tag:
            yield i, c

def cells(field, r):
    a = r.answer
    return [str(s).replace('\t', ' ').replace('\n', ' ')[:2000] for s in
            (r.verdict + (' (coarse)' if r.coarse else ''), field, r.case.tag, a.grade, r.case.ask, a.reading, a.text if a.text is not None else a.words, r.judges, r.why, '; '.join(a.conditions))]

def work(args):
    field, seed, count, only, program, teeth, part, parts = args
    quod, out = Quod(program), []
    try:
        for i, c in cases(field, seed, count, only):
            if i % parts != part:
                continue
            r = settle(c, quod)
            alive = []
            if teeth and r.verdict == 'agree':
                every = list(itertools.islice(mutants(r.value), 200))
                chosen = random.Random(c.ask).sample(every, min(3, len(every)))
                alive = [(c.ask, show(m)) for m in chosen if weigh(c, r.answer, m).verdict == 'agree']
                alive = (len(chosen), alive)
            out.append((i, c.tag, r.verdict, r.coarse, r.skipped, cells(field, r), alive))
    finally:
        quod.close()
        close_all()
    return out

def main():
    p = argparse.ArgumentParser(description=__doc__, formatter_class=argparse.RawDescriptionHelpFormatter)
    p.add_argument('field', nargs='?', default='all')
    p.add_argument('seed', nargs='?', type=int, default=1)
    p.add_argument('count', nargs='?', type=int, default=20)
    p.add_argument('--tsv')
    p.add_argument('--all', action='store_true')
    p.add_argument('--teeth', action='store_true')
    p.add_argument('--only', default='')
    p.add_argument('--jobs', type=int, default=1)
    p.add_argument('--quod')
    o = p.parse_args()
    if o.field != "all" and not os.path.exists(os.path.join(HERE, "fields", o.field + ".py")):
        p.error(f'no field {o.field}; there are: {", ".join(fields())}')
    began, rows = time.time(), []
    for f in fields() if o.field == 'all' else [o.field]:
        jobs = [(f, o.seed, o.count, o.only, o.quod, o.teeth, k, o.jobs) for k in range(o.jobs)]
        if o.jobs == 1:
            rows += work(jobs[0])
        else:
            with multiprocessing.Pool(o.jobs) as pool:
                rows += sorted((r for part in pool.map(work, jobs) for r in part), key=lambda r: r[0])
    path = o.tsv or os.path.join(HERE, 'out', f'{o.field}-{o.seed}.tsv')
    os.makedirs(os.path.dirname(os.path.abspath(path)), exist_ok=True)
    with open(path, 'w') as f:
        f.write('\t'.join(COLUMNS) + '\n')
        f.writelines('\t'.join(r[5]) + '\n' for r in rows if o.all or r[2] != 'agree')
    table = collections.OrderedDict()
    for r in rows:
        table.setdefault((r[5][1], r[1]), collections.Counter())[r[2]] += 1
    wide = max([len(f'{f} {t}') for f, t in table] + [5]) + 2
    print(' ' * wide + ''.join(f'{v:>16}' for v in VERDICTS))
    for (f, t), c in table.items():
        print(f'{f + " " + t:{wide}}' + ''.join(f'{c[v] or "":>16}' for v in VERDICTS))
    total = collections.Counter(r[2] for r in rows)
    print(f'{"all":{wide}}' + ''.join(f'{total[v]:>16}' for v in VERDICTS))
    coarse = sum(r[3] for r in rows)
    if coarse:
        print(f'{coarse} of the agreed have certified digits that no judge was precise enough to test to the end')
    missing = collections.Counter(n for r in rows for n in r[4])
    if missing:
        print('judges that are not installed, and how many cases missed them: ' + ', '.join(f'{n} {k}' for n, k in missing.items()))
    if o.teeth:
        tried, alive = sum(r[6][0] for r in rows if r[6]), [a for r in rows if r[6] for a in r[6][1]]
        print(f'{tried} spoiled answers, {len(alive)} not noticed')
        for q, m in alive[:20]:
            print(f'  {q}  with  {m[:150]}')
    for r in rows:
        if r[2] in ('disagree', 'judges-disagree'):
            print(f'{r[2].upper()} [{r[5][3]}] {r[5][4]}\n    quod: {r[5][6][:200]}\n    {r[5][8][:400]}')
    print(f'{len(rows)} cases in {time.time() - began:.0f} s, written to {path}')
    sys.exit(1 if total['disagree'] else 0)

if __name__ == '__main__':
    main()
