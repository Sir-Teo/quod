// Which parts of the engine do everyday questions run? crates/quod-split makes the core of the engine from them, the part
// that the Ask page loads first. For this it sets a mark at every branch of the engine, and the marks that a question
// comes to are the parts it needs.
//   node scripts/hot.js file            find them out, for the engine that was just built: scripts/build-web.sh does so
//   node scripts/hot.js                 write the names of the functions to scripts/hot.txt, which serves where there is no Node
//   node scripts/hot.js why quod_ask.tally   which of these questions run functions whose names begin so, how many bytes of
//                                       them, and how many no other question runs; target/heavy.tsv has the names
//   node scripts/hot.js check           which of these questions need the rest of the engine, and which a table that is fetched
// A list that is out of date costs time and never an answer: what is not in the core comes with the rest.
'use strict';
const fs = require('fs'), path = require('path'), { spawnSync } = require('child_process');
const ROOT = path.join(__dirname, '..'), WEB = path.join(ROOT, 'web'), LIST = process.argv[2] || path.join(__dirname, 'hot.txt');
const WHOLE = path.join(ROOT, 'target/wasm32-unknown-unknown/web/quod_wasm.wasm');

// What people ask first: school, home, work, a look at the world. These are typed letter by letter, and to them come the
// simple ones among the questions that the tests ask. A question that nobody understands is not among them: for something
// like it, the examples of all areas are looked through, and those lie in the second half. Nor is a file that is opened.
const TYPED = `
2+2|7*8|3/4 + 5/6|1/3 + 1/4|2^10|100!|sqrt(50)|-3 * (4 - 9)|0.1 + 0.2|12.5 / 4|17 mod 5|1234 * 5678|what is 15% of 80|20% of 150|80 plus 15%|what percent of 80 is 12
percent change from 80 to 100|3 is to 4 as x is to 20|round 3.14159 to 2 places|is 97 prime|factor 360|gcd(12, 18)|lcm of 4 and 6|average of 4, 8, 15|median of 3, 9, 4|standard deviation of 2, 4, 4, 6
2024 in roman numerals|255 in hexadecimal|1010 in binary|0.375 as a fraction|7/8 as a decimal|pi to 20 digits|5 choose 2|probability of rolling a 6|roll two dice
solve 3x = 12|2x + 3 = 7|solve x^2 - 5x + 6 = 0|x^2 + 1 = 0|x^2 > 4|solve x+y=3, x-y=1|expand (a+b)^2|expand (a+b)^5|factor x^2 - 9|factor x^4-1|simplify 2x + 3x
plot x^2|plot sin x|plot 2x + 1|y = x^2 - 4|slope of the line through (1,2) and (3,8)|distance between (0,0) and (3,4)
derivative of x^2|derivative of x^2 sin x|integrate x^2|integrate x^2 from 0 to 1|sum of k from k=1 to 10|sin 30 degrees|log10 1000|e^2
area of a circle with radius 5|rectangle 3 by 4|volume of a sphere with radius 2|right triangle with legs 3 and 4|circumference of a circle with diameter 10|area of a triangle with base 4 and height 3
60 mph to m/s|72 fahrenheit in celsius|5 feet in cm|10 kg in pounds|2 cups in ml|3 hours in minutes|1 mile in km|5 GB in MB|100 km / 2 h|3 m + 20 cm
what day of the week is 2000-01-01|days until 2027-01-01|how many days between 2026-01-01 and 2026-03-01|100 days from 2026-01-01|how old is someone born on 2000-05-17|3:45 pm plus 2 hours 30 minutes
monthly payment on a 200000 loan at 6% for 30 years|1000 at 5% for 10 years|tip 18% on 54.20|split 90 between 4 people|bmi 70 kg 1.75 m|7 l per 100 km for 450 km
capital of Peru|population of France|area of Germany|molar mass of water|boiling point of ethanol|atomic number of iron|speed of light|density of gold|mass of Jupiter|balance Fe + O2 -> Fe2O3
kinetic energy of a 2 kg ball at 3 m/s|voltage for 2 A and 5 ohm|{1,2,3} union {3,4}|is 0.999... equal to 1|slove 3x = 12`.trim().split(/[\n|]/);
// These are asked as often and wait for the second half all the same: a search through many kinds of integrals or the drawing
// of a map, which nothing else in the first half needs, is larger than all that the other questions of a subject share
const LATER = ['limit sin(x)/x as x->0', 'simplify (x^2-1)/(x-1)', 'distance from Paris to Tokyo'];
// Notebooks begin with the first half as well: the one that is shown to a new visitor, the first tutorial, and cells as people
// write them, those of one line in one notebook. The core of the notebook sends them, because it writes a cell anew first
const CORE = path.join(ROOT, 'target/wasm32-unknown-unknown/web/quod_notebook.wasm');
const FIRST = fs.readFileSync(path.join(WEB, 'notebook.js'), 'utf8').match(/const STARTER = `([^`]*)`/)[1].replace(/\$\{[^}]*\}/g, '').replace(/\\\\/g, '\\');
const NOTEBOOKS = [FIRST, fs.readFileSync(path.join(ROOT, 'docs/tutorials/first-steps.quod'), 'utf8'), ...`
2+2 ~ 1/3 + 1/4 ~ 2^100 ~ 100! ~ N[Pi, 30] ~ Sqrt[50] ~ 0.1 + 0.2 ~ (2 + 3 I)^2 ~ Sin[Pi/6] ~ 5 Meter
a = 3 ~ b = a^2 + 1 ~ a b ~ f[x_] := x^2 + 1 ~ f[3] ~ f[y] ~ Table[f[n], {n, 1, 5}] ~ Sum[k^2, {k, 1, 10}] ~ Clear[a]
Expand[(a + b)^3] ~ Factor[x^2 - 9] ~ Simplify[2 x + 3 x] ~ Solve[x^2 - 5 x + 6 == 0, x] ~ D[x^2 Sin[x], x] ~ Integrate[x^2, x] ~ Integrate[x^2, {x, 0, 1}]
Plot[x^2, {x, -2, 2}] ~ Plot[{Sin[x], Cos[x]}, {x, 0, 2 Pi}] ~ Show[Plot[x, {x, 0, 1}]]
list = {3, 1, 2} ~ Sort[list] ~ Total[list] ~ Mean[list] ~ Length[list] ~ list[[1]] ~ Range[10] ~ Map[Sqrt, {1, 4, 9}] ~ Select[Range[10], EvenQ] ~ Max[list]
m = {{1, 2}, {3, 4}} ~ Det[m] ~ Inverse[m] ~ m . {1, 1} ~ MatrixForm[m] ~ Transpose[m]
If[2 > 1, "yes", "no"] ~ Do[Print[i], {i, 3}] ~ StringLength["hello"] ~ Mod[17, 5] ~ PrimeQ[97] ~ FactorInteger[360] ~ GCD[12, 18] ~ Round[3.7] ~ x > 2 ~ undefined[3] ~ 1/0 ~ 2 +`.trim().split('\n').map(l => `quod notebook 1\n${l.split(' ~ ').map((c, k) => `\n--- code c${k}\n${c}\n`).join('')}`)];
const SETS = ['school', 'money', 'units', 'places', 'dates', 'science', 'numbers'];
const ALWAYS = TYPED.length + LATER.length + NOTEBOOKS.length;
const ASK = [...TYPED, ...LATER, ...NOTEBOOKS, ...SETS.flatMap(f => fs.readFileSync(path.join(ROOT, 'tests/ask', `${f}.tsv`), 'utf8').split('\n').filter(l => l && l[0] !== '#').map(l => l.split('\t')[0]))];

// So many of the questions from the tests may need the second half: those that would bring the most into the first one that
// few others use. The ones that are typed above are all answered without it, and so are the notebooks.
const SPARED = 0.08;

// As web/worker.js and web/notebook.js say who asks: the date, the language and the time
const HEAD = '2026-12-31 en-GB 1798711200', CELL = '2026-12-31 en-GB - 20'; // a notebook says how long a cell may take

/** The exports of a module; `seen` hears the names of the packs that are read. */
async function load(module, seen = () => {}) {
  const pack = (at, n) => {
    const name = new TextDecoder().decode(new Uint8Array(w.memory.buffer, at, n)), b = fs.readFileSync(path.join(WEB, 'packs', `${name}.pack`));
    seen(name);
    const p = w.quod_input(b.length);
    new Uint8Array(w.memory.buffer, p, b.length).set(b);
  };
  const w = (await WebAssembly.instantiate(module, { env: { quod_now: () => performance.now() / 1000, quod_pack: pack } })).exports;
  return w;
}
/** The second half for a first one: see web/worker.js. */
function join(core, rest) {
  const from = Object.entries(core).find(e => e[0].startsWith('quod-'))[1].value, all = { ...core };
  for (let k = from; k < core.table.length; k++) all[(k - from).toString(16)] = core.table.get(k);
  new WebAssembly.Instance(rest, { core: all });
}
let notebook;
function ask(w, q) {
  const input = t => {
    const b = new TextEncoder().encode(t), p = w.quod_input(b.length);
    new Uint8Array(w.memory.buffer, p, b.length).set(b);
  };
  const call = (f, t, a) => {
    input(t);
    const r = w[f](a), n = new DataView(w.memory.buffer).getUint32(r, true);
    return JSON.parse(new TextDecoder().decode(new Uint8Array(w.memory.buffer, r + 4, n)));
  };
  const all = [];
  if (NOTEBOOKS.includes(q)) {
    const nb = new WebAssembly.Instance(notebook ??= new WebAssembly.Module(fs.readFileSync(CORE)), {}).exports;
    const core = cmd => {
      const b = new TextEncoder().encode(JSON.stringify(cmd)), p = nb.nb_input(b.length);
      new Uint8Array(nb.memory.buffer, p, b.length).set(b);
      const r = nb.nb_call(), n = new DataView(nb.memory.buffer).getUint32(r, true);
      return JSON.parse(new TextDecoder().decode(new Uint8Array(nb.memory.buffer, r + 4, n)));
    };
    const s = core({ do: 'open', name: 'a.quod', text: q });
    if (s.error) throw new Error(s.error);
    core({ do: 'runall' });
    for (let a; !(a = core({ do: 'next' })).done;) {
      if (a.reset) w.quod_reset();
      const answer = a.reset ? null : call('quod_answer', `${CELL}\n${a.ask}`);
      all.push(answer);
      core({ do: 'reply', answer });
    }
    if (all.length < 3) throw new Error(`a notebook of scripts/hot.js does not run: ${q.slice(0, 200)}`);
    return JSON.stringify(all);
  }
  for (let k = 1; k <= q.length && TYPED.includes(q); k++) all.push(call('quod_ask_reading', `${HEAD}\n${q.slice(0, k)}`));
  all.push(call('quod_preview', q));
  w.quod_reset();
  let r = call('quod_ask', `${HEAD}\n${q}`);
  all.push(r);
  while (r.more) all.push(r = call('quod_ask_next', '', 100));
  return JSON.stringify(all);
}
(async () => {
  if (process.argv[2] === 'check') {
    const read = f => new WebAssembly.Module(fs.readFileSync(f)), whole = await load(read(WHOLE)), core = read(path.join(WEB, 'core.wasm')), second = read(path.join(WEB, 'rest.wasm'));
    let late = [], wrong = 0, packs = [];
    for (const q of ASK) {
      const one = () => load(core, n => packs.push(`${q.replace(/\s+/g, ' ').slice(0, 70)} (${n.replace(/-[0-9a-f]+$/, '')})`));
      let w = await one(), said;
      try { said = ask(w, q); } catch {
        late.push(q);
        w = await one();
        join(w, second);
        said = ask(w, q);
      }
      if (said !== ask(whole, q)) { wrong++; console.log(`  another answer: ${q}`); }
    }
    console.log(`${ASK.length - late.length} of ${ASK.length} questions are answered by the core alone${late.length ? `, and not: ${late.slice(0, 40).map(q => q.replace(/\s+/g, ' ').slice(0, 70)).join(' | ')}` : ''}`);
    packs = [...new Set(packs)];
    console.log(`${packs.length} fetch a table: ${packs.join(' | ')}`);
    // More than a few means that the list does not belong to this engine, and everybody waits for all of it
    process.exitCode = wrong || late.length > ASK.length / 10 ? 1 : 0;
  } else {
    // A copy of the engine notes the places it comes to, in globals with a bit for each
    const MARKED = WHOLE.replace('.wasm', '.marked.wasm'), MARKS = WHOLE.replace('.wasm', '.marks.txt');
    const r = spawnSync(process.env.SPLIT || path.join(ROOT, 'target/release/quod-split'), [WHOLE, MARKED, MARKS], { encoding: 'utf8' });
    if (r.status !== 0) throw new Error(r.stderr || String(r.error));
    const size = [], names = [], from = [];
    for (const l of fs.readFileSync(MARKS, 'utf8').trim().split('\n')) {
      const [n, ...v] = l.split(' ');
      from.push(size.length); names.push(n); size.push(...v.map(Number));
    }
    const module = new WebAssembly.Module(fs.readFileSync(MARKED));
    fs.rmSync(MARKED); fs.rmSync(MARKS);
    const asked = [];
    for (const q of ASK) {
      const w = await load(module), hit = new Set();
      ask(w, q);
      for (let g = 0; g * 32 < size.length; g++) for (let v = w[`c${g}`].value, k = 32 * g; v; v >>>= 1, k++) if (v & 1) hit.add(k);
      asked.push(hit);
    }
    if (process.argv[2] === 'why') {
      const mine = new Set(from.flatMap((f, k) => names[k].startsWith(process.argv[3]) ? Array.from({ length: (from[k + 1] ?? size.length) - f }, (_, i) => f + i) : []));
      const by = [];
      asked.forEach(s => s.forEach(f => { if (mine.has(f)) by[f] = (by[f] || 0) + 1; }));
      const sum = v => v.reduce((n, f) => n + size[f], 0);
      const rows = asked.map((s, k) => { const v = [...s].filter(f => mine.has(f)); return [sum(v), sum(v.filter(f => by[f] === 1)), ASK[k].replace(/\s+/g, ' ').slice(0, 100)]; }).filter(r => r[0]);
      rows.sort((a, b) => b[0] - a[0]).forEach(r => console.log(`${String(r[0]).padStart(8)}${String(r[1]).padStart(8)}  ${r[2]}`));
      console.log(`${rows.length} questions run ${sum([...mine].filter(f => by[f]))} of ${sum([...mine])} bytes`);
      return;
    }
    // With the function for an entry of an area go the texts of the entry. A question that is refused looks through every
    // entry for something like it, and that may take the second half
    const each = new Set(from.filter((_, k) => names[k].startsWith('quod_areas.each.')));
    each.forEach(f => { size[f] += 600; });
    asked.forEach((s, k) => { if ([...s].filter(f => each.has(f)).length > 1000) { asked[k] = new Set([...s].filter(f => !each.has(f))); } });
    // Who else comes to this place? What few questions come to goes with them: a map that four of them draw is as large as one
    // that is drawn for one of them
    const users = [];
    const left = new Set(ASK.keys().filter(k => !LATER.includes(ASK[k]) || k >= ALWAYS));
    left.forEach(k => asked[k].forEach(f => { users[f] = (users[f] || 0) + 1; }));
    const own = k => [...asked[k]].reduce((n, f) => n + size[f] / users[f] ** 2, 0);
    for (let n = Math.floor(ASK.length * SPARED); n > 0; n--) {
      const [k, most] = [...left].filter(k => k >= ALWAYS).map(k => [k, own(k)]).reduce((a, b) => b[1] > a[1] ? b : a);
      if (!most) break;
      left.delete(k);
      asked[k].forEach(f => users[f]--);
    }
    const hot = new Set([...left].flatMap(k => [...asked[k]])), run = from.map((f, k) => [f, names[k]]).filter(f => hot.has(f[0]));
    // The numbers of places fit this very engine, the names of functions roughly any
    fs.writeFileSync(LIST, process.argv[2] ? `marks\n${[...hot].sort((a, b) => a - b).join('\n')}\n` : `${[...new Set(run.map(f => f[1]))].sort().join('\n')}\n`);
    console.log(`${run.length} functions are run by everyday questions, and ${hot.size} of ${size.length} places in them and others are come to`);
  }
})();
