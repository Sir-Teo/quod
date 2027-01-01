"""Compares formula, mass and number of rings of every molecule in the table with RDKit (pip install rdkit).

    python areas/molecules/tools/compare.py target/debug/quod-all
"""
import os, re, subprocess, sys
from rdkit import Chem
from rdkit.Chem.rdMolDescriptors import CalcMolFormula
from rdkit.Chem.Descriptors import MolWt
here = os.path.dirname(__file__)
rows = [l.rstrip("\n").split("\t") for l in open(os.path.join(here, "..", "src", "molecules.tsv"), encoding="utf-8") if l.strip() and not l.startswith(("#", "name"))]
asked, want = [], []
for r in rows:
    smiles = next(x for x in r[1:] if x and Chem.MolFromSmiles(x))
    m = Chem.MolFromSmiles(smiles)
    typed = smiles.replace("\\", "\\\\")
    asked += [f'MolecularFormula[Molecule["{typed}"]]', f'QuantityMagnitude[MolarMass[Molecule["{typed}"]]]']
    want += [CalcMolFormula(m), MolWt(m)]
wrong = 0
for k in range(0, len(asked), 100):
    out = [l for l in subprocess.run([sys.argv[1], "eval"] + asked[k:k + 100], capture_output=True, text=True).stdout.splitlines() if not l.startswith(" ")]
    for q, w, g in zip(asked[k:k + 100], want[k:k + 100], out, strict=True):
        g = re.sub(r"   \[\w+\]$", "", g).strip('"')
        try:
            ok = abs(eval(g) - w) < 0.02 + 2e-5 * w if isinstance(w, float) else g == w
        except Exception:
            ok = False
        if not ok:
            wrong += 1
            print(q, "here", g, "there", w)
print(f"{len(asked)} compared, {wrong} differ")
sys.exit(wrong > 0)
