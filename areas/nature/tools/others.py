"""Makes src/others.txt from others.tsv and answers of the GBIF Backbone Taxonomy (doi 10.15468/39omei, CC BY 4.0), one line for
each name: canonicalName|status|kingdom|phylum|class|order|family|genus|species|matchType, from
https://api.gbif.org/v1/species/match?strict=true&name=...
Usage: python -I others.py others.tsv gbif.txt > ../src/others.txt
A line: names|latin|kingdom|phylum|class|order|family. GBIF names no class for bony fish, and the place stays empty."""
import sys
G = {l.split('|')[0]: l.rstrip('\n').split('|') for l in open(sys.argv[2], encoding='utf-8')}
for l in open(sys.argv[1], encoding='utf-8'):
    if l.startswith('#') or not l.strip(): continue
    names, latin = l.rstrip('\n').split('\t')
    g = G.get(latin)
    if g is None or g[1] != 'ACCEPTED' or g[9] != 'EXACT': print('missing', latin, file=sys.stderr); continue
    print('|'.join([names, latin] + g[2:7]))
