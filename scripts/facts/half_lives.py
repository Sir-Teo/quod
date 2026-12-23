#!/usr/bin/env python3
"""Write crates/quod-ask/data/half-lives.tsv from the NUBASE2020 table: half_lives.py nubase_4.mas20.txt > half-lives.tsv

The table: https://www-nds.iaea.org/amdc/ame2020/nubase_4.mas20.txt (Chinese Physics C 45, 030001, CC BY 3.0).
Columns: mass number, atomic number, symbol, half-life, uncertainty in the last digits' unit, unit.
"""
import sys
WANT = """H-3 Be-7 Be-10 C-11 C-14 N-13 O-15 F-18 Na-22 Na-24 Al-26 P-32 P-33 S-35 Cl-36 K-40 K-42 Ca-41 Ca-45 Ca-47 Sc-46 Ti-44 Cr-51 Mn-54 Fe-52 Fe-55 Fe-59 Fe-60 Co-57 Co-58 Co-60 Ni-59 Ni-63
Cu-64 Cu-67 Zn-65 Ga-67 Ga-68 Ge-68 As-74 As-76 Se-75 Se-79 Br-77 Br-82 Kr-81 Kr-85 Rb-82 Rb-86 Rb-87 Sr-82 Sr-85 Sr-89 Sr-90 Y-90 Zr-89 Zr-93 Zr-95 Nb-95 Mo-99 Tc-99 Tc-99m Ru-103 Ru-106 Pd-103 Pd-107 Ag-111
Cd-109 In-111 In-113m Sn-126 Sb-124 Sb-125 Te-128 Te-132 I-123 I-124 I-125 I-129 I-131 Xe-133 Xe-135 Cs-134 Cs-135 Cs-137 Ba-133 Ba-140 La-138 La-140 Ce-141 Ce-144 Pr-144 Nd-144 Pm-147 Sm-147 Sm-151 Sm-153 Eu-152 Eu-154 Eu-155 Gd-153
Tb-161 Ho-166 Er-169 Tm-170 Yb-169 Lu-176 Lu-177 Hf-182 Ta-182 W-188 Re-186 Re-187 Re-188 Ir-192 Au-195 Au-198 Hg-203 Tl-201 Tl-204 Tl-208 Pb-210 Pb-212 Pb-214 Bi-209 Bi-210 Bi-212 Bi-213 Bi-214 Po-208 Po-209 Po-210 Po-212 Po-214 Po-218
At-210 At-211 Rn-219 Rn-220 Rn-222 Fr-223 Ra-223 Ra-224 Ra-226 Ra-228 Ac-225 Ac-227 Ac-228 Th-227 Th-228 Th-229 Th-230 Th-231 Th-232 Th-234 Pa-231 Pa-233 Pa-234 U-232 U-233 U-234 U-235 U-236 U-237 U-238 U-239 Np-237 Np-239
Pu-236 Pu-238 Pu-239 Pu-240 Pu-241 Pu-242 Pu-243 Pu-244 Am-241 Am-243 Cm-242 Cm-244 Cm-245 Cm-247 Cm-248 Bk-247 Bk-249 Cf-249 Cf-251 Cf-252 Es-253 Es-254 Fm-257 Md-258 No-259 Lr-262 Lr-266 Rf-267 Db-268 Sg-269 Bh-270 Hs-277 Mt-278 Ds-281 Rg-282 Cn-285 Nh-286 Fl-289 Mc-290 Lv-293 Ts-294 Og-294""".split()
found = {}
for l in open(sys.argv[1], encoding="latin-1"):
    if l.startswith("#"):
        continue
    a, z, state, name = int(l[0:3]), int(l[4:7]), l[7], l[11:16].strip()
    symbol = name.lstrip("0123456789")
    if state not in "01" or state == "1" and l[16] != "m":
        continue
    half, unit, err = l[69:78].strip(), l[78:80].strip(), l[81:88].strip()
    found[f"{symbol}-{a}{'m' if state == '1' else ''}"] = (a, z, half, err, unit)
for w in WANT:
    a, z, half, err, unit = found.get(w, (0, 0, "", "", ""))
    if "stbl" in half or not half or half[0] in "<>~" or "#" in half:
        print("skipped", w, half, file=sys.stderr)
        continue
    print(w, z, a, half, err, unit, sep="\t")
