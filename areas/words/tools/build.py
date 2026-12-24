#!/usr/bin/env python3
"""Makes the four tables of this area from their sources, which are read as text and never run:

  dictionary.deflate  Open English WordNet 2026, https://en-word.net/downloads/english-wordnet-2026-json.zip, unpacked
  sounds.deflate      CMU Pronouncing Dictionary, https://github.com/cmusphinx/cmudict, cmudict.dict
  list.deflate        English Speller Database (SCOWL), https://github.com/en-wl/wordlist, branch v2, data/scowl-pre.txt
  forms.deflate       the same: plurals, past tenses, comparisons and spellings that the rules in rules() do not give

  and the file index.sense of Princeton WordNet 3.1, which says how often each meaning was met in a body of texts

  python3 -I tools/build.py <folder of the WordNet json files> <cmudict.dict> <scowl-pre.txt> <index.sense>

A pack is text, compressed by DEFLATE. What the lines hold stands at the function that writes them.
Words above size 80 and Australian ones stay out: they have licences of their own.
"""
import glob, json, os, re, sys, unicodedata, zlib

OUT = os.path.join(os.path.dirname(os.path.abspath(__file__)), "..", "src")
wordnet, cmu, scowl, met = sys.argv[1:5]


def pack(name, lines):
    text = "\n".join(lines) + "\n"
    c = zlib.compressobj(9, zlib.DEFLATED, -15)
    data = c.compress(text.encode()) + c.flush()
    # The size first, so that nobody has to guess how much room it takes
    open(os.path.join(OUT, name), "wb").write(len(text.encode()).to_bytes(4, "little") + data)
    print(f"{name}: {len(lines)} lines, {len(text.encode())} bytes, packed {len(data)}")


def fold(t):
    t = unicodedata.normalize("NFD", t.replace("\u2019", "'"))
    return "".join(c for c in t if not unicodedata.combining(c)).lower()


# ---------- the word list ----------

INFO = re.compile(r"^\d\d( |$)")
VARIANT = re.compile(r"^(\+|([ABZCD_][.=?v~V@x-]* ?)+(\{\d+\})?)$")
LEMMA = re.compile(r"^[-@!]?(?P<w>.*?)[*@~!-]?(?: <(?P<pos>[^/>]*)(?P<cls>/[^>]*)?>)?(?: \{(?P<note>[^}]*)\})?(?: \((?P<use>[^)]*)\))?$")
LEVEL = {"": 0, ".": 1, "=": 2, "?": 3, "v": 4, "~": 5, "V": 6, "@": 7, "-": 8, "x": 9}


def codes(v):
    """"AV Bv" -> {A: 6, B: 4}. British stands for -ize as well unless Z is named; Canada and Australia are left aside."""
    d = {m[0]: LEVEL[m[1:]] for m in v.replace("+", "").split() if not m.startswith("{")}
    if "_" in d or not d:
        x = d.get("_", 0)
        return {"A": x, "B": x, "Z": x}
    if "B" in d:
        d.setdefault("Z", d["B"])
    return {k: d[k] for k in "ABZ" if k in d}


def derived(text):
    """`(A B: focused | AV Bv: focussed), focusing` -> per place a list of (word, codes)"""
    places = []
    for part in re.findall(r"\([^)]*\)|[^,()]+", text):
        part = part.strip()
        if not part:
            continue
        alts = []
        for a in part.strip("()").split(" | "):
            head, _, w = a.rpartition(": ")
            w = w.strip()
            level = codes("_" + head if head[:1] in "~.=?vV@-x" and head else head)
            if w and w[-1] in "-!@~*" and len(w) > 1:
                if w[-1] in "!@":
                    continue
                if w[-1] == "-":
                    level = {k: max(x, 5) for k, x in level.items()}
                w = w[:-1]
            if w and w != "-":
                alts.append((w, level))
        places.append(alts)
    return places


words, forms, spellings = {}, {}, {}


def add(w, rank, bad):
    if re.fullmatch(r"[a-z]+", w):
        old = words.get(w, (9, ""))
        words[w] = (min(rank, old[0]), old[1] or bad)


for group in open(scowl, encoding="utf-8").read().split("\n\n"):
    lemma, level, seen, by_code = {}, {}, {}, {"A": {}, "B": {}, "Z": {}}
    for line in group.splitlines():
        line = line.split(" #")[0].rstrip().replace("{british: ", "{british ")
        parts = line.split(": ")
        if not INFO.match(parts[0]):
            continue
        info = parts.pop(0)
        size = int(info[:2])
        if size > 80 or re.search(r"\b(AU|CA)\b", info):
            continue
        rank = 1 if info.startswith("35 []") else 2 if "[ukfreq]" in info and size == 35 else next(r for top, r in ((35, 3), (40, 4), (50, 5), (60, 6), (70, 7), (80, 8)) if size <= top)
        variant = {"A": 0, "B": 0, "Z": 0}
        if len(parts) > 0 and VARIANT.match(parts[0]):
            variant = codes(parts.pop(0))
            if not variant:
                continue
        if not parts:
            continue
        m = LEMMA.match(parts[0])
        name = m["w"].strip()
        # The dash stands for the word above; with a code, for the word above of that code
        same = name in ("", "-") or parts[0].startswith("- ") or parts[0] == "-"
        w = lemma.get(min(variant, key=lambda c: (variant[c], c))) if same else name
        if w is None:
            continue
        if not same:
            lemma.update({c: w for c in variant if variant[c] <= level.get(c, 9)})
            level.update({c: min(x, level.get(c, 9)) for c, x in variant.items()})
        bad = next((u for u in ("offensive-1", "offensive-2", "vulgar-1", "vulgar-3") if u in (m["use"] or "")), "")
        rare = min(variant.values())
        if rare > 6:
            continue
        pos, cls = m["pos"] or "", (m["cls"] or "")
        plain = pos not in ("abbr", "pre", "suf", "wp", "we", "x") and not re.search("person|surname|place|name|upper|trademark|abbr", cls)
        if plain:
            add(w, rank, bad)
        places = derived(": ".join(parts[1:])) if len(parts) > 1 else []
        kinds = {"n": "n", "v": "v", "aj": "a", "av": "a", "a": "a", "m": "nv", "n_v": "nv", "aj_av": "a"}.get(pos, "")
        for k in kinds if plain and rare <= 5 else "":
            entry = seen.setdefault((w, k, m["note"] or ""), {})
            if rare == 0:
                for c in variant:
                    if variant[c] == 0:
                        by_code[c].setdefault(k, set()).add(w)
            entry["rank"] = min(rank, entry.get("rank", 9))
            real = [[a for a in p if not a[0].endswith(("'s", "'"))] for p in places]
            if k == "n":
                if pos in ("m", "n_v"):
                    real = real[-1:] if len(real) in (3, 4) else []
                slot = {0: real[0]} if real else {}
            elif k == "v":
                if len(real) == 3:
                    slot = {0: real[0], 2: real[1], 3: real[2]}
                elif len(real) == 4:
                    slot = dict(enumerate(real))
                else:
                    slot = {}
            else:
                slot = dict(enumerate(real[:2]))
            for i, alts in slot.items():
                for a, c in alts:
                    if c and min(c.values()) <= 5 and a not in [x[0] for x in entry.setdefault(i, [])]:
                        entry[i].append((a, c))
        if plain:
            for p in places:
                for a, c in p:
                    if c and min(c.values()) <= 6:
                        add(a, rank, bad)
    for key, e in seen.items():
        old = forms.setdefault(key, {"rank": 9})
        old["rank"] = min(old["rank"], e["rank"])
        for i in range(4):
            for a in e.get(i, []):
                if a[0] not in [x[0] for x in old.setdefault(i, [])]:
                    old[i].append(a)
    for k in "nva":
        us, uk, oxford = (sorted(by_code[c].get(k, ())) for c in "ABZ")
        if us and uk and us != uk and all(re.fullmatch("[a-z]+", x) for x in us + uk):
            spellings.setdefault((us[0], uk[0]), ([x for x in oxford if x not in uk], []))[1].append(k)


def rules(w, k):
    """The regular forms of a noun, a verb and an adjective. src/data.rs has the same rules."""
    vowel = "aeiou"
    cons_y = len(w) > 1 and w[-1] == "y" and w[-2] not in vowel
    s = w[:-1] + "ies" if cons_y else w + "es" if w.endswith(("s", "x", "z", "ch", "sh")) else w + "s"
    if k == "n":
        return [s]
    ed = w + "d" if w[-1] == "e" else w[:-1] + "ied" if cons_y else w + "ed"
    if k == "v":
        ing = w[:-1] + "ing" if w[-1] == "e" and len(w) > 2 and w[-2] not in "eoy" else w + "ing"
        return [ed, ed, ing, s]
    return [ed[:-1] + "r", ed[:-1] + "st"]


def slot(alts):
    """`dreamed/dreamt`, `traveled^A/travelled^B`; a word that only some use stands behind a star"""
    out = []
    for w, c in sorted(alts, key=lambda a: min(a[1].values())):
        here = {k for k in c if c[k] <= 3}
        if not here:
            out.append(w + "*")
        elif "A" in here and "B" not in here and any("B" in x[1] and x[1]["B"] <= 3 for x in alts if x[0] != w):
            out.append(w + "^A")
        elif "B" in here and "A" not in here and any("A" in x[1] and x[1]["A"] <= 3 for x in alts if x[0] != w):
            out.append(w + "^B")
        else:
            out.append(w)
    return "/".join(out)


found = {}
for (w, k, note), e in forms.items():
    n = {"n": 1, "v": 4, "a": 2}[k]
    if not re.fullmatch("[a-z]+", w):
        continue
    if k == "v" and not e.get(1):
        e[1] = e.get(0, [])
    have = [slot(e.get(i, [])) for i in range(n)]
    # A verb with a form missing says nothing; a noun without a plural says that it has none
    if k == "v" and not all(have) or k == "a" and all(not x or x.endswith("*") for x in have):
        continue
    found.setdefault((w, k), {}).setdefault(tuple(have), []).append(note)
# word|kind|forms|for which meaning; without a line the rules hold
lines = []
for (w, k), ways in found.items():
    if len(ways) > 1:
        ways.pop(("",), None)
    for have, notes in ways.items():
        if len(ways) == 1 and list(have) == rules(w, k) and k != "a":
            continue
        lines.append(f"{w}|{k}|" + ",".join(have) + ("|" + "; ".join(filter(None, notes)) if len(ways) > 1 and any(notes) else ""))
for (us, uk), (z, kinds) in spellings.items():
    lines.append(f"{us}|=|{uk}{''.join(f'/{x}' for x in z)}|{''.join(kinds)}")
pack("forms.deflate", sorted(set(lines)))

# ---------- the dictionary ----------

synsets, senses, entries = {}, {}, {}
for f in sorted(glob.glob(os.path.join(wordnet, "*.json"))):
    name = os.path.basename(f)
    if name == "frames.json":
        continue
    data = json.load(open(f, encoding="utf-8"))
    if not name.startswith("entries-"):
        synsets.update(data)
        continue
    for lemma, parts in data.items():
        for pos, part in parts.items():
            for s in part.get("sense", []):
                senses[s["id"]] = (lemma, s["synset"])
            entries.setdefault(lemma, []).append((pos[0], part))
order = {k: i for i, k in enumerate(sorted(synsets))}
RUDE, RUDEST = {}, ("ethnic slur", "obscenity", "vulgarism", "dirty word")
for sid, s in synsets.items():
    for t in s.get("exemplifies", []):
        for m in synsets[t]["members"]:
            if m in RUDEST:
                RUDE[sid] = m
opposite = {}
for lemma, parts in entries.items():
    for _, part in parts:
        for s in part.get("sense", []):
            t = s.get("exemplifies", [])
            if any(senses.get(x, ("",))[0] in RUDEST for x in t):
                RUDE[s["synset"]] = "marked"
            for a in s.get("antonym", []):
                if a in senses:
                    opposite.setdefault((s["synset"], lemma), []).append(senses[a][0])


def clean(t):
    return re.sub(r"\s+", " ", t.replace("|", "/")).strip()


rows = []
for sid in sorted(synsets):
    s = synsets[sid]
    ex = next((x if isinstance(x, str) else x.get("text", "") for x in s.get("example", [])), "")
    near = [order[x] for x in s.get("similar", []) + s.get("also", []) if x in order]
    up = [order[x] for x in s.get("hypernym", []) + s.get("instance_hypernym", []) if x in order]
    against = [f"{m}={a}" for m in s["members"] for a in opposite.get((sid, m), [])]
    pos = {"s": "a"}.get(s["partOfSpeech"], s["partOfSpeech"])
    rows.append([pos.upper() if sid in RUDE else pos, ";".join(s["members"]), clean(s["definition"][0]), clean(ex), " ".join(map(str, near)), " ".join(map(str, up)), ";".join(against)])
# WordNet's order of the meanings, for words that have several: first the kind of word that was met most often in the texts
# whose words were counted by meaning. A tree is a plant before anybody trees an animal, and to run comes before a run.
count = {}
for line in open(met, encoding="utf-8"):
    key, _, _, n = line.split()
    lemma, rest = key.split("%")
    k = (lemma, "?nvara"[int(rest[0])])
    count[k] = count.get(k, 0) + int(n)
several = []
for lemma, parts in entries.items():
    by = {}
    for pos, part in parts:
        by.setdefault({"s": "a"}.get(pos, pos), []).extend(order[s["synset"]] for s in part.get("sense", []))
    ids = [i for _, v in sorted(by.items(), key=lambda x: (-count.get((lemma.lower().replace(" ", "_"), x[0]), 0), "nvar".index(x[0]))) for i in dict.fromkeys(v)]
    if len(ids) > 1:
        several.append(f"{lemma}|{' '.join(map(str, ids))}")
# Meaning by meaning, one column after the other, which packs better than row by row: kind of word (a capital: rude),
# members, definition, example, alike, above, opposites. A line with a form feed ends each column.
pack("dictionary.deflate", [x for c in range(7) for x in [r[c] for r in rows] + ["\f"]] + sorted(several))

# In the list only words that are rude in their first meaning: "monkey" is a word for everyone
first = {l.lower() for l, p in entries.items() if any(s["synset"] in RUDE for s in p[0][1].get("sense", [])[:1])}
# Read through by hand: words that both sources leave unmarked, and harmless ones whose first meaning WordNet calls rude
ALSO = set("bastard bimbo bollocks boob chinky clit coolie cum dildo golliwog gook gyp halfbreed homo honky kaffir lesbo limey minge negress negro poofter redskin retard sambo slag spaz spic spick squaw tit titty tranny wank wanker wog".split())
HARMLESS = set("blame blamed blasted blooming buns cattish catty cooly craps crashing cuckoo damning darn darned deuced dicker dickens dicky dike dump fathead filth firecracker flaming goof goofball guinea gringo hindquarters icky jack jackass keister lousy mickey mongrel pee piddling poop pouf prat puss rotten screwing shucks stinking taco tom urine cocotte derriere diddley diddly mick nance nates eff paddy redneck strumpet tush weewee".split())
for w in list(words):
    r, bad = words[w]
    if w in HARMLESS:
        words[w] = (r, "")
    elif w in ALSO:
        words[w] = (r, "hand")
    elif not bad and w in first:
        words[w] = (r, "wordnet")
for (w, k, _), e in forms.items():
    if words.get(w, (0, ""))[1]:
        for i in range(4):
            for a, _ in e.get(i, []):
                if a in words:
                    words[a] = (words[a][0], "form")
        if k != "a":
            for a in rules(w, k):
                if a in words:
                    words[a] = (words[a][0], "form")
# a word, how common it is (1 most, 8 least), and ! if it can offend
pack("list.deflate", [f"{w}{r}{'!' if bad else ''}" for w, (r, bad) in sorted(words.items())])
print("can offend:", sum(1 for x in words.values() if x[1]))

# ---------- how words sound ----------

VOWELS = "AA AE AH AO AW AY EH ER EY IH IY OW OY UH UW".split()
OTHERS = "B CH D DH F G HH JH K L M N NG P R S SH T TH V W Y Z ZH".split()
# One sign for each sound: a vowel without stress, with the main one, with a second one
SIGN = {v + str(s): chr(ord("0") + 3 * i + s) for i, v in enumerate(VOWELS) for s in range(3)}
SIGN.update({c: chr(ord("a") + i) for i, c in enumerate(OTHERS)})
lines = []
for line in open(cmu, encoding="utf-8"):
    w, *p = line.split("#")[0].split()
    w = re.sub(r"\(\d+\)$", "", w)
    if re.fullmatch(r"[a-z][a-z'-]*", w):
        lines.append(f"{w} {''.join(SIGN[x] for x in p)}")
# The first way to say a word stays the first
seen = {}
for l in lines:
    w, s = l.split(" ")
    seen.setdefault(w, [])
    if s not in seen[w]:
        seen[w].append(s)
pack("sounds.deflate", [f"{w} {' '.join(s)}" for w, s in sorted(seen.items())])
