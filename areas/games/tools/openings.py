# Makes src/openings.txt from the five tables of github.com/lichess-org/chess-openings (CC0 1.0).
#   python3 -I openings.py <folder with eco_a.tsv ... eco_e.tsv> <src>
# Lines of up to 14 half moves: what people name is among the first ones.
import sys
v = []
for f in 'abcde':
    for l in open(f'{sys.argv[1]}/eco_{f}.tsv', encoding='utf8').read().splitlines()[1:]:
        eco, name, pgn = l.split('\t')
        if sum(not w.endswith('.') for w in pgn.split()) <= 14: v.append((eco, name, pgn))
open(sys.argv[2] + '/openings.txt', 'w', encoding='utf8').write(''.join('\t'.join(x) + '\n' for x in v))
print(len(v))
