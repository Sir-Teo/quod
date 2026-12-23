// node try.js folder part part ... : the core alone, parts brought when called.
const fs = require("fs"), dir = process.argv[2], parts = process.argv[3].split(",");
const log = [];
let core;
const load = k => {
  const t = performance.now();
  const bytes = fs.readFileSync(`${dir}/${parts[k]}.wasm`);
  new WebAssembly.Instance(new WebAssembly.Module(bytes), { core });
  log.push(`${parts[k]} ${bytes.length} bytes in ${(performance.now() - t).toFixed(1)} ms`);
};
const t0 = performance.now();
core = new WebAssembly.Instance(new WebAssembly.Module(fs.readFileSync(process.argv[4] || `${dir}/core.wasm`)), { env: { quod_load: load } }).exports;
console.log(`core ready after ${(performance.now() - t0).toFixed(1)} ms`);
const ask = q => {
  const b = new TextEncoder().encode(q), p = core.quod_input(b.length);
  new Uint8Array(core.memory.buffer, p, b.length).set(b);
  const t = performance.now(), r = core.quod_ask();
  const s = new TextDecoder().decode(new Uint8Array(core.memory.buffer, r, core.quod_length()));
  return [s, performance.now() - t];
};
for (const q of process.argv.slice(5)) {
  const n = log.length, [s, ms] = ask(q);
  console.log(s.trimEnd() + `\n  ${ms.toFixed(1)} ms, loaded: ${log.slice(n).join("; ") || "nothing"}\n`);
}
