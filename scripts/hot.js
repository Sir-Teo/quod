// Which parts of the engine do everyday questions run? crates/quod-split makes the core of the engine from them, the part
// that the Ask page loads first. For this it sets a mark at every branch of the engine, and the marks that a question
// comes to are the parts it needs.
//   node scripts/hot.js file            find them out, for the engine that was just built: scripts/build-web.sh does so
//   node scripts/hot.js                 write the names of the functions to scripts/hot.txt, which serves where there is no Node
//   node scripts/hot.js why quod_ask.tally   which of these questions run functions whose names begin so, how many bytes of
//                                       them, and how many no other question runs; target/heavy.tsv has the names
//   node scripts/hot.js check [file]    which of these questions, or of those in a file, need more than the core and how much more,
//                                       and which a table; and whether the engine in pieces gives the same as the whole one
// Other questions say which of the parts behind the core are wanted together.
// A list that is out of date costs time and never an answer: what is not in the core is fetched.
'use strict';
const fs = require('fs'), path = require('path'), { spawnSync } = require('child_process');
const ROOT = path.join(__dirname, '..'), WEB = path.join(ROOT, 'web'), LIST = process.argv[2] || path.join(__dirname, 'hot.txt');
const WHOLE = path.join(ROOT, 'target/wasm32-unknown-unknown/web/quod_wasm.wasm');

// What people ask first: school, home, work, a look at the world. These are typed letter by letter, and to them come the
// simple ones among the questions that the tests ask. A question that nobody understands is not among them: for something
// like it, the examples of all areas are looked through, and those are not in the core. Nor is a file that is opened.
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
// These are asked as often and are not in the core all the same: a search through many kinds of integrals or the drawing of a
// map, which nothing else in the core needs, is larger than all that the other questions of a subject share
const LATER = ['limit sin(x)/x as x->0', 'simplify (x^2-1)/(x-1)', 'distance from Paris to Tokyo'];
// Notebooks begin with the core as well: the one that is shown to a new visitor, the first tutorial, and cells as people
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

// So many of the questions from the tests may need more than the core: those that would bring the most into it that
// few others use. The ones that are typed above are all answered without it, and so are the notebooks.
const SPARED = 0.08;

// What others ask, in the same words as people do: what these come to lies together in the parts. Every third of them will do
const MORE = ['algebra', 'asked-nearby', 'asked-own', 'asked-school', 'asked-second', 'bare', 'calculus', 'everyday', 'figures', 'geometry', 'phrasing', 'plots', 'science', 'units']
  .flatMap(f => fs.readFileSync(path.join(ROOT, 'tests/ask', `${f}.tsv`), 'utf8').split('\n').filter(l => l && l[0] !== '#').map(l => l.split('\t')[0])).filter((_, k) => k % 3 === 0);

// What so many of them come to is fetched at once, together
const OFTEN = 0.006;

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
    // The engine as the page has it against the one that it was made from
    const QuodJoin = require(path.join(WEB, 'join.js')), tool = new WebAssembly.Module(fs.readFileSync(path.join(WEB, 'unpack.wasm')));
    const unpack = b => { const u = new WebAssembly.Instance(tool).exports, to = u.room(b.length); new Uint8Array(u.memory.buffer, to, b.length).set(b); while (u.block()); return new Uint8Array(u.memory.buffer, u.module(), u.done()).slice(); };
    const whole = new WebAssembly.Module(fs.readFileSync(WHOLE)), core = new WebAssembly.Module(unpack(fs.readFileSync(path.join(WEB, 'core.qz'))));
    const modules = new Map(), packs = [], sum = v => v.reduce((a, b) => a + b, 0), list = process.argv[3] ? fs.readFileSync(process.argv[3], 'utf8').trim().split('\n') : ASK;
    let wrong = 0, late = [];
    for (const q of list) {
      const came = [], parts = { get: n => { came.push(n); return modules.get(n); }, set: (n, m) => modules.set(n, m) }, file = (folder, n) => fs.readFileSync(path.join(WEB, folder, n));
      const w = QuodJoin({ core, tool, get: n => file('parts', `${n}.part`), pack: n => { packs.push(`${q.replace(/\s+/g, ' ').slice(0, 70)} (${n.replace(/-[0-9a-f]+$/, '')})`); return file('packs', `${n}.pack`); }, parts });
      const said = w => { try { return ask(w, q); } catch (e) { return `broke off: ${e.message}`; } }, a = said(w);
      if (came.length) late.push([q, came]);
      if (a !== said(await load(whole))) { wrong++; console.log(`  another answer: ${q}${a.startsWith('broke') ? `, ${a}` : ''}`); }
    }
    const size = n => fs.statSync(path.join(WEB, 'parts', `${n}.part`)).size;
    console.log(`${list.length - late.length} of ${list.length} questions are answered by the core alone; the others fetch ${(sum(late.map(l => l[1].length)) / late.length).toFixed(1)} parts of ${(sum(late.flatMap(l => l[1].map(size))) / late.length / 1000).toFixed(0)} kB on average`);
    const row = ([q, v]) => `  ${String(v.length).padStart(3)} ${String(Math.round(sum(v.map(size)) / 1000)).padStart(5)} kB  ${q.replace(/\s+/g, ' ').slice(0, 60).padEnd(60)} ${v.map(n => n.replace(/-[0-9a-f]{16}$/, '')).join(' ').slice(0, 150)}`;
    if (process.argv[3]) console.log(late.map(row).join('\n')); else console.log(late.slice(0, 40).map(row).join('\n'));
    const fetch = [...new Set(packs)];
    console.log(`${fetch.length} fetch a table: ${fetch.join(' | ')}`);
    // More than a few means that the list does not belong to this engine
    process.exitCode = wrong || !process.argv[3] && late.length > ASK.length / 10 ? 1 : 0;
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
    /** The marks that were come to since the last look. */
    const look = w => {
      const hit = new Set();
      for (let g = 0; g * 32 < size.length; g++) { const c = w[`c${g}`]; for (let v = c.value, k = 32 * g; v; v >>>= 1, k++) if (v & 1) hit.add(k); c.value = 0; }
      return hit;
    };
    const asked = [];
    for (const q of ASK) { const w = await load(module); ask(w, q); asked.push(look(w)); }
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
    // entry for something like it, and that may take a later part
    const each = new Set(from.filter((_, k) => names[k].startsWith('quod_areas.each.')));
    each.forEach(f => { size[f] += 600; });
    const few = s => [...s].filter(f => each.has(f)).length > 1000 ? new Set([...s].filter(f => !each.has(f))) : s;
    asked.forEach((s, k) => { asked[k] = few(s); });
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
    // The others in a row, with one engine as long as it lasts
    const more = []; // what each of the others comes to
    ASK.keys().filter(k => !left.has(k)).forEach(k => more.push(asked[k]));
    // The others in a row, with one engine as long as it lasts
    const often = new Map(), count = s => s.forEach(f => often.set(f, (often.get(f) || 0) + 1));
    ASK.keys().filter(k => !left.has(k)).forEach(k => count(asked[k]));
    for (let k = 0; k < MORE.length;) {
      const w = await load(module);
      try { for (; k < MORE.length; k++) { ask(w, MORE[k]); more.push(few(look(w))); } } catch { k++; }
    }
    const hot = new Set([...left].flatMap(k => [...asked[k]])), run = from.map((f, k) => [f, names[k]]).filter(f => hot.has(f[0]));
    // The numbers of places fit this very engine, the names of functions roughly any
    const lines = v => v.map(f => `${f}\n`).join(''), sorted = v => [...v].sort((a, b) => a - b), times = new Map();
    more.forEach(s => s.forEach(f => { if (!hot.has(f)) times.set(f, (times.get(f) || 0) + 1); }));
    const then = sorted(times.keys()), many = f => times.get(f) >= more.length * OFTEN, fn = new Int32Array(size.length);
    from.forEach((f, k) => fn.fill(k, f, from[k + 1] ?? size.length));
    // What fewer come to goes by area and crate. The entries of all areas are one thing: something like a question that nobody
    // understands is looked for in all of them. Code of Rust itself that was made for one of these goes with the one whose code the
    // question comes to most
    const whose = n => { const v = n.split('.'), k = v.findIndex(w => /^(quod|area)_/.test(w)); return k < 0 ? '' : v[k] === 'quod_areas' && v[k + 1] === 'each' ? 'entries' : v[k].replace(/^area_/, ''); };
    const owner = names.map(whose), groups = {}, done = new Set();
    for (const s of more) {
      const mine = [...s].filter(f => times.has(f) && !many(f)), by = {};
      for (const f of mine) { const o = owner[fn[f]]; if (o) by[o] = (by[o] || 0) + size[f]; }
      const most = Object.entries(by).reduce((a, b) => b[1] > a[1] ? b : a, ['rust', 0])[0];
      for (const f of mine) if (!done.has(f)) { done.add(f); (groups[owner[fn[f]] || most] ??= []).push(f); }
    }
    fs.writeFileSync(LIST, process.argv[2] ? `marks\n${lines(sorted(hot))}often\n${lines(then.filter(many))}${Object.keys(groups).sort().map(o => `${o}\n${lines(sorted(groups[o]))}`).join('')}` : lines([...new Set(run.map(f => f[1]))].sort()));
    console.log(`${run.length} functions are run by everyday questions, and ${hot.size} of ${size.length} places in them and others are come to. ${MORE.length} more questions come to ${then.length} others, and ${then.filter(many).length} of these by more than ${100 * OFTEN} % of them`);
  }
})();
