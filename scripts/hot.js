// Which functions of the engine do everyday questions run? Writes their names to a list, from which crates/quod-split
// makes the core of the engine, the part that the Ask page loads first.
//   node scripts/hot.js [file]          find them out; scripts/build-web.sh does so. Without a file the list goes to
//                                       scripts/hot.txt, which serves where there is no Node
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
const SETS = ['school', 'money', 'units', 'places', 'dates', 'science', 'numbers'];
const ASK = [...TYPED, ...LATER, ...SETS.flatMap(f => fs.readFileSync(path.join(ROOT, 'tests/ask', `${f}.tsv`), 'utf8').split('\n').filter(l => l && l[0] !== '#').map(l => l.split('\t')[0]))];

// So many of the questions from the tests may need the second half: those that would bring the most into the first one that
// few others use. The ones that are typed above are all answered without it.
const SPARED = 0.08;

// As web/worker.js says who asks: the date, the language and the time
const HEAD = '2026-12-31 en-GB 1798711200';

/** The exports of a module; `seen` hears the names of the packs that are read. */
async function load(bytes, more, seen = () => {}) {
  const pack = (at, n) => {
    const name = new TextDecoder().decode(new Uint8Array(w.memory.buffer, at, n)), b = fs.readFileSync(path.join(WEB, 'packs', `${name}.pack`));
    seen(name);
    const p = w.quod_input(b.length);
    new Uint8Array(w.memory.buffer, p, b.length).set(b);
  };
  const w = (await WebAssembly.instantiate(await WebAssembly.compile(bytes), { env: { quod_now: () => performance.now() / 1000, quod_pack: pack, ...more } })).exports;
  return w;
}
/** A module that says a number: its one function has a body of so many bytes, and the machine names that when it translates it. */
function mark(n) {
  const u = v => { const o = []; do { o.push(v & 127 | (v > 127 ? 128 : 0)); v >>>= 7; } while (v); return o; };
  const body = Buffer.concat([Buffer.from([0]), Buffer.alloc(n, 1), Buffer.from([0x0b])]), size = u(body.length);
  new WebAssembly.Instance(new WebAssembly.Module(Buffer.concat([Buffer.from([0, 97, 115, 109, 1, 0, 0, 0, 1, 4, 1, 0x60, 0, 0, 3, 2, 1, 0, 7, 5, 1, 1, 102, 0, 0, 10, ...u(1 + size.length + body.length), 1, ...size]), body]))).exports.f();
}
const MARK = 1 << 20;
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
  for (let k = 1; k <= q.length && TYPED.includes(q); k++) all.push(call('quod_ask_reading', `${HEAD}\n${q.slice(0, k)}`));
  all.push(call('quod_preview', q));
  w.quod_reset();
  let r = call('quod_ask', `${HEAD}\n${q}`);
  all.push(r);
  while (r.more) all.push(r = call('quod_ask_next', '', 100));
  return JSON.stringify(all);
}
/** The names in a mangled name, as `path` in crates/quod-split does it. */
function names(n) {
  if (!n.startsWith('_R')) return n;
  const v = [];
  for (let i = 2; i < n.length;) {
    if (n[i] === 'K') { const k = n.indexOf('_', i), to = k < 0 ? n.length : k; v.push(n.slice(i, to)); i = to + 1; }
    else if (n[i] === 's' || n[i] === 'B') {
      const k = n.indexOf('_', i), to = k < 0 ? n.length : k + 1;
      if (n[i] === 's' && n[i - 1] !== 'C') v.push(n.slice(i, to));
      i = to;
    }
    else if (/[1-9]/.test(n[i])) {
      const d = n.slice(i).match(/^\d+/)[0], from = i + d.length + (n[i + d.length] === '_'), to = Math.min(from + +d, n.length);
      v.push(n.slice(from, to));
      i = to;
    } else i++;
  }
  return v.join('.');
}
/** The names in a module, by the number of the function. */
function table(file) {
  const [s] = WebAssembly.Module.customSections(new WebAssembly.Module(fs.readFileSync(file)), 'name'), b = new Uint8Array(s || 0), out = [];
  let i = 0;
  const u = () => { let r = 0, k = 0, c; do { c = b[i++]; r += (c & 127) * 2 ** k; k += 7; } while (c > 127); return r; };
  while (i < b.length) {
    const kind = b[i++], end = u() + i;
    if (kind === 1) for (let n = u(); n > 0; n--) { const k = u(), l = u(); out[k] = Buffer.from(b.subarray(i, i + l)).toString(); i += l; }
    i = end;
  }
  if (!out.length) throw new Error(`${file} has no names`);
  return out;
}

(async () => {
  if (process.argv[2] === 'run') {
    // A section of its own makes each copy a module that is translated anew, so the functions of each question are seen
    const bytes = fs.readFileSync(WHOLE);
    for (const [k, q] of ASK.entries()) {
      const w = await load(Buffer.concat([bytes, Buffer.from([0, 4, 1, 0x71, k & 127, k >> 7])]));
      mark(MARK + k);
      ask(w, q);
    }
  } else if (process.argv[2] === 'check') {
    const whole = await load(fs.readFileSync(WHOLE)), core = fs.readFileSync(path.join(WEB, 'core.wasm')), second = fs.readFileSync(path.join(WEB, 'rest.wasm'));
    let late = [], wrong = 0, packs = [];
    for (const q of ASK) {
      let rest = false;
      const w = await load(core, { quod_load() { rest = true; new WebAssembly.Instance(new WebAssembly.Module(second), { core: w }); } }, n => packs.push(`${q} (${n.replace(/-[0-9a-f]+$/, '')})`));
      if (ask(w, q) !== ask(whole, q)) { wrong++; console.log(`  another answer: ${q}`); }
      if (rest) late.push(q);
    }
    console.log(`${ASK.length - late.length} of ${ASK.length} questions are answered by the core alone${late.length ? `, and not: ${late.slice(0, 40).join(' | ')}` : ''}`);
    console.log(`${packs.length} fetch a table: ${packs.join(' | ')}`);
    // More than a few means that the list does not belong to this engine, and everybody waits for all of it
    process.exitCode = wrong || late.length > ASK.length / 10 ? 1 : 0;
  } else {
    // The machine says which functions it translates, and it translates a function when it first runs
    const r = spawnSync(process.execPath, ['--wasm-lazy-compilation', '--wasm-lazy-validation', '--no-wasm-tier-up', '--trace-wasm-compilation-times', __filename, 'run'], { encoding: 'utf8', maxBuffer: 1 << 28 });
    if (r.status) throw new Error(r.stderr || r.stdout.slice(-2000));
    const all = table(WHOLE), size = [], asked = [];
    for (const [, f, n] of r.stdout.matchAll(/#(\d+) using.*?bodysize (\d+)/g)) {
      if (n > MARK && f === '0') asked.push(new Set());
      else { size[f] = +n; asked.at(-1)?.add(+f); }
    }
    if (asked.length !== ASK.length) throw new Error(`${asked.length} of ${ASK.length} questions were seen`);
    // With the function for an entry of an area go the texts of the entry. A question that is refused looks through every
    // entry for something like it, and that may take the second half
    const each = new Set(all.keys().filter(f => names(all[f] || '').startsWith('quod_areas.each.')));
    each.forEach(f => { if (size[f]) size[f] += 600; });
    asked.forEach((s, k) => { if ([...s].filter(f => each.has(f)).length > 1000) { asked[k] = new Set([...s].filter(f => !each.has(f))); } });
    // Who else runs this function? What few questions run goes with them: a map that four of them draw is as large as one
    // that is drawn for one of them
    const users = [];
    const left = new Set(ASK.keys().filter(k => !LATER.includes(ASK[k]) || k >= TYPED.length + LATER.length));
    left.forEach(k => asked[k].forEach(f => { users[f] = (users[f] || 0) + 1; }));
    const own = k => [...asked[k]].reduce((n, f) => n + size[f] / users[f] ** 2, 0);
    for (let n = Math.floor(ASK.length * SPARED); n > 0; n--) {
      const [k, most] = [...left].filter(k => k >= TYPED.length + LATER.length).map(k => [k, own(k)]).reduce((a, b) => b[1] > a[1] ? b : a);
      if (!most) break;
      left.delete(k);
      asked[k].forEach(f => users[f]--);
    }
    const hot = new Set([...left].flatMap(k => [...asked[k]]).map(f => names(all[f])));
    fs.writeFileSync(LIST, [...hot].sort().join('\n') + '\n');
    console.log(`${hot.size} names of functions that everyday questions run`);
  }
})();
