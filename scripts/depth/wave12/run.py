"""The truths of tests/depth/wave12 as they were worked out: every task with an assert or a second way beside it.

    cd scripts/depth/wave12; python run.py a_algebra_calculus     one of the files, needs SymPy, mpmath, NumPy, SciPy and networkx, for some tasks pari and pint

It prints question, truth in words, how it was found, and what else counts. The tables hold the same truths in the notation of docs/DEPTH.md."""
import sys,collections,importlib,common
for m in sys.argv[1:]: importlib.import_module(m)
for l,s,r in common.ROWS: print(l,s,*r,sep=' | ')
print(collections.Counter((r[0]) for _,_,r in common.ROWS),collections.Counter(l for l,_,_ in common.ROWS),collections.Counter(s for _,s,_ in common.ROWS))
