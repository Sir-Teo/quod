// The engine for the pages: how it comes in, and the worker that answers questions with it.
// The core does what people ask every day, and a page can begin with it. All else is in parts by subject. The worker fetches one
// when a question needs it (join.js), and when nobody waits for anything the page fetches them one behind the other, so that
// later questions find them on the device and Quod works without a connection.
'use strict';
const QuodParts = (() => {
  const own = document.currentScript?.src, base = own ? new URL('.', own).href : '';
  /** Of a file the answer of the server, or an error in plain words. */
  async function get(file) {
    const r = await fetch(base + file);
    if (!r.ok) throw new Error(r.status === 404 ? `${file} is missing. Run scripts/build-web.sh.` : `The server answered ${r.status}.`);
    return r;
  }
  const mb = n => (n / 1e6).toFixed(1);
  const all = {
    /** In a notebook that carries its engine, what gives the bytes of a file. */
    inside: null,
    /** The packed files as they came, for a page that saves them again. Only what `held` is asked for. */
    packed: new Map(),
    tool: null,
    /** unpack.wasm, as a module. */
    unpack() { return this.tool ??= (this.inside ? Promise.resolve(this.inside('unpack.wasm')) : get('unpack.wasm').then(r => r.arrayBuffer())).then(b => { this.packed.set('unpack.wasm', new Uint8Array(b)); return WebAssembly.compile(b); }).catch(e => { this.tool = null; throw e; }); },
    /** The files of the parts that belong to this core, those that most questions need first. */
    files(core) {
      const b = new Uint8Array(WebAssembly.Module.customSections(core, 'parts')[0]);
      let at = 0, n = 0;
      for (let s = 0, v = 128; v > 127; s += 7) { v = b[at++]; n |= (v & 127) << s; }
      const all = new TextDecoder().decode(b.subarray(at, at + n)).split('\n').filter(Boolean), first = k => /^often/.test(k) ? 0 : /^entries/.test(k) ? 1 : 2;
      return all.map((k, i) => [first(k), i, `parts/${k}.part`]).sort((a, b) => a[0] - b[0] || a[1] - b[1]).map(k => k[2]);
    },
    /** Of every part the bytes, by file; `tell` hears how many are there. */
    async parts(core, tell) {
      const all = new Map(), wanted = this.files(core), left = wanted.slice();
      await Promise.all(Array.from({ length: 6 }, async () => { for (let f; (f = left.shift());) { all.set(f, new Uint8Array(await (await self.caches?.match(base + f) || await get(f)).arrayBuffer())); tell(`${all.size} of ${wanted.length}`); } }));
      return new Map(wanted.map(f => [f, all.get(f)]));
    },
    /** Brings every part onto the device that is not there, one after the other and behind everything else; `busy` says when somebody waits for an answer. */
    async keep(core, busy) {
      if (this.inside || !self.caches || navigator.connection?.saveData) return;
      const c = await caches.open('quod'), all = new Set(this.files(core).map(f => base + f)), here = new Set();
      for (const k of await c.keys()) if (k.url.endsWith('.part')) { if (all.has(k.url)) here.add(k.url); else await c.delete(k); }
      for (const f of all) {
        if (here.has(f)) continue;
        do await new Promise(ok => setTimeout(ok, busy() ? 500 : 0)); while (busy());
        const r = await fetch(f, { priority: 'low' });
        if (!r.ok) return; // renewed on the server; the next visit has the new ones
        await c.put(f, r);
      }
    },
    /** `core` or `notebook` as a module, compiled while it comes in. `tell` hears how much of it is there, as "1.1 of 2.3 MB". With `keep`
        it is kept unpacked for the next visit; with `held` its packed form is at hand in `packed`. */
    async module(name, tell = () => {}, { keep = false, held = false } = {}) {
      const file = `${name}.qz`;
      // All at once: what unpacks it is there when the first bytes are
      const coming = this.inside ? null : get(file), tool = this.unpack();
      coming?.catch(() => {}); tool.catch(() => {});
      const made = base ? '' : URL.createObjectURL(new Blob([`(${QuodUnpack})()`], { type: 'text/javascript' })), w = new Worker(made || `${base}unpack.js`);
      const done = new Promise((ok, no) => {
        w.onmessage = ({ data }) => { if (data.module) ok(data.module); else if (data.error) no(new Error(data.error)); if (!data.module || !keep) w.terminate(); };
        w.onerror = e => { e.preventDefault(); no(new Error(e.message || 'A worker did not start.')); };
      });
      done.catch(() => {});
      try {
        w.postMessage({ tool: await tool, keep: keep && base ? name : '' });
        if (!coming) w.postMessage(this.inside(file));
        else {
          const r = await coming, size = +r.headers.get('content-length'), known = size && !r.headers.get('content-encoding') ? ` of ${mb(size)}` : '', had = [];
          let got = 0;
          for (const from = r.body.getReader(); ;) {
            const { done: end, value } = await from.read();
            if (end) break;
            got += value.length;
            tell(`${mb(got)}${known} MB`);
            if (held) had.push(value);
            w.postMessage(value, held ? [] : [value.buffer]);
          }
          if (held) this.packed.set(file, new Uint8Array(await new Blob(had).arrayBuffer()));
        }
        w.postMessage({ end: true });
        return await done;
      } catch (e) { w.terminate(); throw e; } finally { if (made) setTimeout(() => URL.revokeObjectURL(made), 5000); }
    },
    base,
  };
  return all;
})();
/** One worker that answers, for the Ask page and for the examples of the documentation. */
const QuodEngine = () => ({
  module: null, tool: null, worker: null, spare: null, seq: 0, open: new Map(),
  waiting: false, // whether the worker fetches something
  parts: new Map(), // the modules of those that were fetched so far, for new workers
  files: new Map(), // what calculations may read, by name
  async load(tell) {
    this.spare = new Worker(`${QuodParts.base}worker.js`); // it can wait as well as anybody, and is there then
    [this.module, this.tool] = await Promise.all([QuodParts.module('core', tell, { keep: true }), QuodParts.unpack()]);
    this.start();
  },
  /** What no question needed yet comes onto the device as well, while nobody asks. */
  more() { return QuodParts.keep(this.module, () => this.open.size > 0); },
  start() {
    const w = this.worker = this.spare || new Worker(`${QuodParts.base}worker.js`);
    this.spare = null;
    this.waiting = false;
    w.onmessage = ({ data }) => {
      if (this.worker !== w) return;
      // Whatever the worker is doing, every question waits with it
      if ('waiting' in data) { this.waiting = data.waiting; for (const o of [...this.open.values()]) if (o.msg.kind === 'ask') o.hear(data); return; }
      if (data.part) { this.parts.set(data.part, data.module); return; }
      this.open.get(data.id)?.hear(data);
      // An engine that broke off in the middle of something is not asked again
      if (data.crash && this.worker === w) this.stop({});
    };
    w.onerror = e => { e.preventDefault(); this.stop({ crash: e.message || 'the worker did not start' }); };
    w.postMessage({ core: this.module, tool: this.tool, parts: this.parts });
    for (const [name, bytes] of this.files) w.postMessage({ kind: 'lend', name, bytes });
  },
  /** Let calculations read a file; without bytes, no longer. A new worker gets it as well. */
  lend(name, bytes) {
    if (bytes) this.files.set(name, bytes); else this.files.delete(name);
    this.worker?.postMessage({ kind: 'lend', name, bytes });
  },
  /** Send a request; `hear` gets every reply until it returns true. */
  send(msg, hear) {
    const id = ++this.seq;
    this.open.set(id, { msg, hear: data => { if (hear(data)) this.open.delete(id); } });
    this.worker.postMessage({ id, ...msg });
    if (this.waiting && msg.kind === 'ask') hear({ waiting: true });
  },
  /** The one reply to a request. */
  reply(msg) { return new Promise(ok => this.send(msg, r => { ok(r); return true; })); },
  /** End what is running. The compiled engine is at hand, so a new worker is ready in a moment. */
  stop(why) {
    const open = [...this.open.values()];
    this.open.clear();
    this.worker.terminate();
    this.start();
    for (const o of open) o.hear(why);
  },
});
