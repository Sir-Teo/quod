// Puts the engine together in a worker, piece by piece. The core has what everyday questions need. All else is in about two
// hundred parts, by subject, and each of them is fetched at the moment when a question first comes to a function in it: the engine
// waits on the spot and goes on, and nothing has to be asked again. crates/quod-split makes the parts and says how it works.
// The worker of the Ask page loads this file, and the one of the notebook is made from the text of this function.
'use strict';
/** `core` and `tool` are modules, the core of the engine and what unpacks the parts. `get(name)` gives the bytes of a part, and
    `pack(name)` those of a table. `parts` has the modules of the parts that are here already, by name, and `fresh(name, module)`
    hears of every new one. Gives what the engine can do. */
const QuodJoin = ({ core, tool, get, pack, parts = new Map(), fresh = () => {} }) => {
  let w, lost = 0;
  const text = (at, n) => new TextDecoder().decode(new Uint8Array(w.memory.buffer, at, n));
  // What is waited for does not count as time that a question took
  const waited = f => { const t = performance.now(); try { return f(); } finally { lost += performance.now() - t; } };
  w = new WebAssembly.Instance(core, { env: {
    quod_now: () => (performance.now() - lost) / 1000,
    quod_pack: (at, n) => waited(() => { const b = pack(text(at, n)), to = w.quod_input(b.length); new Uint8Array(w.memory.buffer, to, b.length).set(b); }),
  } }).exports;

  // ---------- the list that the core carries ----------
  const list = new Uint8Array(WebAssembly.Module.customSections(core, 'parts')[0]);
  let at = 0;
  const num = () => { let v = 0, s = 0, b; do { b = list[at++]; v |= (b & 127) << s; s += 7; } while (b > 127); return v; };
  let n = num();
  const names = new TextDecoder().decode(list.subarray(at, at += n)).split('\n'), here = new Set(), kinds = [], owner = [];
  for (n = num(); n--;) { const from = at++; let k = num(); const takes = k; at += k; k = num(); at += k; kinds.push([list.subarray(from, at), takes]); }
  for (n = num(); n--;) { const k = num(), p = num(); for (let i = 0; i < k; i++) owner.push(p); }

  // ---------- the parts ----------
  const from = Object.entries(w).find(e => e[0].startsWith('quod-'))[1].value, own = { ...w };
  for (let k = from; k < w.table.length; k++) own[(k - from).toString(16)] = w.table.get(k);
  const unpacked = b => {
    const u = new WebAssembly.Instance(tool).exports, to = u.room(b.length);
    new Uint8Array(u.memory.buffer, to, b.length).set(b);
    while (u.block());
    if (!u.done()) throw new Error('A part of the engine did not come whole.');
    return new Uint8Array(u.memory.buffer, u.module(), u.done());
  };
  const bring = place => {
    const name = names[owner[place] - 1];
    if (!here.has(name)) waited(() => {
      let m = parts.get(name);
      if (!m) { m = new WebAssembly.Module(unpacked(get(name))); parts.set(name, m); fresh(name, m); }
      new WebAssembly.Instance(m, { core: own });
      here.add(name);
    });
    return place;
  };

  // ---------- the doors ----------
  /** Writes the code of all doors behind `e`. Nothing here is shared with anything around it, which makes it several times as fast. */
  const doors = (o, e, places, types, first) => {
    for (let i = 0; i < places.length; i++) {
      const b = first[types[i]], k = places[i], t = types[i], at = e;
      e += 2; // the length, of two bytes
      for (let j = 0; j < b.length; j++) o[e++] = b[j];
      let v = k;
      while (v > 63) { o[e++] = v & 127 | 128; v >>>= 7; }
      o[e++] = v; o[e++] = 0x10; o[e++] = 0; o[e++] = 0x11;
      v = t;
      while (v > 127) { o[e++] = v & 127 | 128; v >>>= 7; }
      o[e++] = v; o[e++] = 0; o[e++] = 0x0b;
      const n = e - at - 2;
      o[at] = n & 127 | 128; o[at + 1] = n >>> 7;
    }
    return e;
  };
  // In every place of the table whose part is not here stands a door: it takes what it was called with, brings the part, and calls
  // what stands in the place then. There are about fifty thousand of them, which make a megabyte: too much to send along
  const places = [], types = [];
  owner.forEach((p, k) => { if (p) { places.push(k); types.push(num()); } });
  // No door has more than two bytes for a parameter, or three where there are many, and thirty others
  const o = new Uint8Array(places.reduce((n, _, i) => n + 30 + 3 * kinds[types[i]][1], 1 << 20));
  let e = 0;
  const u = v => { while (v > 127) { o[e++] = v & 127 | 128; v >>>= 7; } o[e++] = v; };
  const signed = v => { while (v > 63) { o[e++] = v & 127 | 128; v >>>= 7; } o[e++] = v; };
  const put = (...b) => { for (const v of b) o[e++] = v; };
  const word = t => { u(t.length); for (let i = 0; i < t.length; i++) o[e++] = t.charCodeAt(i); };
  /** A section, whose length is written into five bytes when it is known. */
  const section = (id, f) => {
    o[e++] = id;
    const from = e;
    f(e += 5);
    for (let k = 0, v = e - from - 5; k < 5; k++, v >>>= 7) o[from + k] = v & 127 | (k < 4 ? 128 : 0);
  };
  // What all doors of a type begin with
  const first = kinds.map(([, takes]) => { const b = [0]; for (let i = 0; i < takes; i++) { b.push(0x20); if (i > 127) b.push(i & 127 | 128, i >>> 7); else b.push(i); } b.push(0x41); return b; });
  put(0, 97, 115, 109, 1, 0, 0, 0);
  section(1, () => { u(kinds.length + 1); for (const [b] of kinds) put(...b); put(0x60, 1, 0x7f, 1, 0x7f); });
  section(2, () => { u(2); word('p'); word('bring'); put(0); u(kinds.length); word('p'); word('table'); put(1, 0x70, 0); u(from); });
  section(3, () => { u(places.length); for (const t of types) u(t); });
  section(9, () => {
    const runs = [];
    places.forEach((k, i) => { if (i && places[i - 1] === k - 1) runs[runs.length - 1][2]++; else runs.push([k, i, 1]); });
    u(runs.length);
    for (const [k, i, n] of runs) { put(0, 0x41); signed(k); put(0x0b); u(n); for (let j = 0; j < n; j++) u(1 + i + j); }
  });
  section(10, () => {
    u(places.length);
    e = doors(o, e, places, types, first);
  });
  new WebAssembly.Instance(new WebAssembly.Module(o.subarray(0, e)), { p: { bring, table: w.table } });
  return w;
};
if (typeof module === 'object') module.exports = QuodJoin;
